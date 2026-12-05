pub mod message;
pub mod app_state;
pub mod subscription;
pub mod xrp;
pub mod btc;
pub mod panes;
pub mod setup;

use iced::Task;
use std::time::Duration;
use crate::bridge::wipe_logic::wipe_wallet_data;
use crate::controller::message::Message;
use crate::controller::app_state::XrpView;
use crate::controller::app_state::{AppState, GateAsk, SettingsView};
use crate::ui::components::orbit;

const SHORT_HISTORY_CAP: usize = 120;           
const SHORT_BUCKET_MS: u64 = 30 * 1000;           
const LONG_HISTORY_CAP: usize = 288;              
const LONG_BUCKET_MS: u64 = 5 * 60 * 1000;        
const SHORT_SPAN_MS: u64 = SHORT_HISTORY_CAP as u64 * SHORT_BUCKET_MS;
const LONG_SPAN_MS: u64 = LONG_HISTORY_CAP as u64 * LONG_BUCKET_MS;

fn within_span(series: Vec<(u64, f32)>, span_ms: u64) -> std::collections::VecDeque<(u64, f32)> {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let oldest = now_ms.saturating_sub(span_ms);
    series.into_iter().filter(|&(ts, _)| ts >= oldest).collect()
}

pub use subscription::subscriptions;

fn close_settings(state: &mut AppState) {
    state.settings_open = false;
    state.settings_view = SettingsView::Main;
    state.prefs_erase_confirm = false;
}

fn forget_everything(state: &mut AppState) {
    xrp::forget_wallet(state);
    xrp::reset_setup_form(state);
    btc::forget_wallet(state);
    btc::reset_setup_form(state);
}

fn set_gate_enabled(state: &mut AppState, on: bool) {
    state.gate_enabled = on;
    crate::settings::set_gate_enabled(on);
}

fn pin_guards(state: &AppState) -> bool {
    state.gate_enabled && crate::gate::exists()
}

fn gate_ask(state: &mut AppState, ask: GateAsk) {
    state.gate_asking = Some(ask);
    state.settings_scroll_y = 0.0;
    state.gate_exists = true;
    state.gate_unlocked = false;
    state.gate_pin_draft = None;
    state.gate_pin_input.clear();
    state.gate_error = None;
    state.gate_error_at = None;
}

fn set_hide_balance(state: &mut AppState, hide: bool) {
    state.hide_balance = hide;
    crate::settings::set_hidden(hide);
}

fn pin_off(state: &mut AppState) {
    set_gate_enabled(state, false);
    crate::gate::delete();
    state.gate_exists = false;
}

fn gate_cancel(state: &mut AppState) {
    if state.gate_wiping {
        return;
    }
    let choosing = std::mem::take(&mut state.gate_choosing);
    let asking = state.gate_asking.take().is_some();
    if !choosing && !asking {
        return;
    }
    state.gate_unlocked = true;
    state.gate_exists = crate::gate::exists();
    state.gate_pin_draft = None;
    state.gate_pin_input.clear();
    state.gate_error = None;
    state.gate_error_at = None;
}

fn gate_fail(state: &mut AppState, message: String) {
    state.gate_error = Some(message);
    state.gate_error_at = Some(std::time::Instant::now());
}

fn gate_wrong_attempt(state: &mut AppState) -> Task<Message> {
    match crate::gate::register_fail() {
        0 => {
            wipe_wallet_data();
            state.gate_wiping = true;
            gate_fail(state, "Wiping data \u{2014} goodbye".to_string());
            Task::perform(
                async { tokio::time::sleep(Duration::from_millis(1800)).await },
                |_| Message::GateWipeDone,
            )
        }
        1 => {
            gate_fail(state, "Wrong PIN \u{2014} 1 attempt left".to_string());
            Task::none()
        }
        n => {
            gate_fail(state, format!("Wrong PIN \u{2014} {n} attempts left"));
            Task::none()
        }
    }
}

pub fn handle_message(state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::SecureClearRequested(field) => {
            state.replace_secure_field(field, String::new());
            state.forget_phrase_line(field);
        }
        Message::EscapeDismiss => {
            state.xrp_grid.menu_open = false;
            state.btc_grid.menu_open = false;
            state.send_asset_picker_open = false;
            if state.gate_choosing || state.gate_asking.is_some() {
                gate_cancel(state);
            } else {
                close_settings(state);
            }
        }
        Message::FocusField(field) => {
            state.request_focus(field);
            state.figure_pressed(field);
            return Task::none();
        }
        Message::FieldClicked(field) => {
            state.figure_pressed(field);
            return Task::none();
        }
        Message::PlainEdit(field, op) => {
            use crate::controller::message::{PlainField, SecureOp};
            if let SecureOp::Paste(_, text) = &op {
                let taken = match field {
                    PlainField::XrpSendRecipient => crate::controller::xrp::take_code(state, text),
                    PlainField::BtcSendRecipient => crate::controller::btc::take_code(state, text),
                    _ => false,
                };
                if taken {
                    return Task::none();
                }
            }
            if state.apply_plain_edit(field, op) {
                after_plain_edit(state, field);
            }
            return Task::none();
        }
        Message::PlainPasteRequested(field) => {
            return iced::clipboard::read_text()
                .map(move |text| Message::PlainPasted(field, text.ok().map(std::sync::Arc::unwrap_or_clone)));
        }
        Message::PlainPasted(field, text) => {
            if let Some(text) = text {
                state.replace_plain_field(field, text);
                after_plain_edit(state, field);
            }
            return Task::none();
        }
        Message::SecureEdit(field, op) => {
            state.apply_secure_edit(field, op);

        }
        Message::Phrase(field, op) => {
            state.apply_phrase_op(field, op);
        }
        Message::SetupTaskOpened(chain, task) => {
            setup::open(state, chain, task);
        }
        Message::SetupCheckStarted(chain) => {
            setup::start_check(state, chain);
        }
        Message::SetupCheckPicked(chain, choice) => {
            setup::pick(state, chain, choice);
        }
        Message::GateDigit(c) => {
            if state.gate_wiping || !c.is_ascii_digit() {
                return Task::none();
            }
            state.gate_error = None;
            state.gate_error_at = None;
            if state.gate_pin_input.chars().count() < crate::gate::PIN_DIGITS {
                state.gate_pin_input.push(c);
                if state.gate_pin_input.chars().count() == crate::gate::PIN_DIGITS {
                    return Task::done(Message::GatePinSubmitted);
                }
            }
        }
        Message::GateBackspace => {
            if state.gate_wiping {
                return Task::none();
            }
            state.gate_pin_input.pop();
            state.gate_error = None;
            state.gate_error_at = None;
        }
        Message::GateBack => {
            if let Some(first) = state.gate_pin_draft.take() {
                state.gate_pin_input = first;
            }
            state.gate_error = None;
            state.gate_error_at = None;
        }
        Message::GateWipeDone => {
            forget_everything(state);
            state.reset_settings();
            close_settings(state);
            state.gate_wiping = false;
            state.gate_exists = false;
            state.gate_asking = None;
            state.gate_error = None;
            state.gate_error_at = None;
        }
        Message::GatePinSubmitted => {
            use crate::gate::PIN_DIGITS;
            if state.gate_pin_input.chars().count() != PIN_DIGITS {
                gate_fail(state, format!("enter all {PIN_DIGITS} digits"));
                return Task::none();
            }
            crate::startup_trace::stamp("PIN entered");
            let pin = std::mem::take(&mut state.gate_pin_input);
            if state.gate_exists {
                match crate::gate::verify_pin(&pin) {
                    Ok(true) => {
                        crate::gate::clear_attempts();
                        state.gate_unlocked = true;
                        crate::startup_trace::stamp("PIN accepted");
                        state.gate_error = None;
                        match state.gate_asking.take() {
                            Some(GateAsk::ShowBalances) => set_hide_balance(state, false),
                            Some(GateAsk::PinOff) => pin_off(state),
                            None => {}
                        }
                    }
                    Ok(false) => return gate_wrong_attempt(state),
                    Err(e) => gate_fail(state, e),
                }
            } else {
                match state.gate_pin_draft.take() {
                    None => {
                        state.gate_pin_draft = Some(pin);
                        state.gate_error = None;
                    }
                    Some(first) if first == pin => {
                        match crate::gate::set_pin(&pin) {
                            Ok(()) => {
                                state.gate_exists = true;
                                state.gate_unlocked = true;
                                state.gate_error = None;
                                if std::mem::take(&mut state.gate_choosing) {
                                    set_gate_enabled(state, true);
                                }
                            }
                            Err(e) => gate_fail(state, format!("Could not save PIN: {e}")),
                        }
                    }
                    Some(_) => {
                        gate_fail(state, "PINs don\u{2019}t match".to_string());
                    }
                }
            }
        }
        Message::GateEnabledToggled(true) => {
            state.gate_choosing = true;
            state.settings_scroll_y = 0.0;
            state.gate_exists = false;
            state.gate_unlocked = false;
            state.gate_pin_draft = None;
            state.gate_pin_input.clear();
            state.gate_error = None;
            state.gate_error_at = None;
        }
        Message::GateEnabledToggled(false) => {
            if state.hide_balance && pin_guards(state) {
                gate_ask(state, GateAsk::PinOff);
            } else {
                pin_off(state);
            }
        }
        Message::GateCancelled => gate_cancel(state),
        Message::Sync => {
            panes::note_ledger(state);
            panes::note_tip(state);
            state.btc_behind_peak = orbit::peak(
                state.btc_behind_peak,
                orbit::btc_node(orbit::socket() == crate::channel::Socket::Live),
            );
            xrp::trade_expiry_check();
            crate::controller::xrp::resync_send_twin(state);
            crate::controller::btc::resync_send_twin(state);
            crate::controller::btc::follow_bump_tier(state);
            state.xrp_grid.flush_if_settled(panes::XRP_KEY);
            state.btc_grid.flush_if_settled(panes::BTC_KEY);
            if state.xrp_view == XrpView::Menu {
                crate::controller::xrp::sync_trade(state);
            }
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            let assets: Vec<(String, f32)> = crate::channel::CHANNEL.rates_rx.borrow()
                .iter().map(|(a, &p)| (a.clone(), p)).collect();

            for (asset, price) in assets {
                if price == 0.0 { continue }
                let short = state.rate_history_short.entry(asset.clone()).or_default();
                if short.back().map_or(true, |&(last_ts, _)| now_ms.saturating_sub(last_ts) >= SHORT_BUCKET_MS) {
                    short.push_back((now_ms, price));
                    if short.len() > SHORT_HISTORY_CAP {
                        short.pop_front();
                    }
                }
                let long = state.rate_history_long.entry(asset).or_default();
                if long.back().map_or(true, |&(last_ts, _)| now_ms.saturating_sub(last_ts) >= LONG_BUCKET_MS) {
                    long.push_back((now_ms, price));
                    if long.len() > LONG_HISTORY_CAP {
                        long.pop_front();
                    }
                }
            }
            return Task::none();
        }
        Message::RateHistoryReceived(history) => {
            for (asset, short) in history {
                state.rate_history_short.insert(asset, within_span(short, SHORT_SPAN_MS));
            }
        }
        Message::RateHistoryLongReceived(history) => {
            for (asset, long) in history {
                state.rate_history_long.insert(asset, within_span(long, LONG_SPAN_MS));
            }
        }
        Message::WindowResized(w, h) => {
            state.window_width = w;
            state.window_height = h;
        }
        Message::Grid(msg) => return panes::handle(state, panes::Chain::Xrp, msg),
        Message::BtcGrid(msg) => return panes::handle(state, panes::Chain::Btc, msg),
        Message::GridShortcut(msg) => return panes::handle_shortcut(state, msg),
        Message::TabChanged(tab) => {
            state.selected_tab = tab;
            state.settings_open = false;
        }
        Message::OpenSettings => {
            state.settings_open = true;
            state.settings_view = SettingsView::Main;
            state.settings_scroll_y = 0.0;
            state.prefs_erase_confirm = false;
        }
        Message::CloseSettings => close_settings(state),
        Message::SettingsShow(view) => {
            use iced::widget::operation::{scrollable, Animation};
            use crate::ui::managebalance::settings::BODY;
            state.settings_view = view;
            state.prefs_erase_confirm = false;
            return if view == SettingsView::Main {
                let y = state.settings_scroll_y;
                scrollable::scroll_to(BODY, scrollable::AbsoluteOffset { x: 0.0, y }, Animation::Instant)
            } else {
                scrollable::snap_to(BODY, scrollable::RelativeOffset::START, Animation::Instant)
            };
        }
        Message::SettingsScrolled(y) => {
            state.settings_scroll_y = y;
        }
        Message::ActivityChanged(val) => {
            state.activity_log = val;
        }
        Message::ActivityTick(now) => {
            state.activity_tick = now;
        }
        Message::HistoryLoadMore(list) => return Task::future(crate::bridge::history_logic::load_more(list)).discard(),
        Message::SystemFontsIndexed => {}
        Message::SocketChanged(socket) => {
            state.socket_laps = orbit::laps(state.socket_laps, socket, std::time::Instant::now());
        }
        Message::FirstFrame => {
            crate::startup_trace::first_frame();
            return crate::utils::fonts::system_fonts_task();
        }
        Message::ActivityDismiss => {
            state.activity_log = None;
            let _ = crate::channel::CHANNEL.activity_tx.send(None);
        }
        Message::ThemeSet(custom) => {
            state.theme = custom.build();
            if let Ok(serde_json::Value::String(name)) = serde_json::to_value(custom) {
                crate::settings::set_theme(&name);
            }
        }
        Message::FocusNext => {
            return iced::widget::operation::focus_next();
        }
        Message::ToggleHideBalance => {
            if state.hide_balance && pin_guards(state) {
                gate_ask(state, GateAsk::ShowBalances);
            } else {
                set_hide_balance(state, !state.hide_balance);
            }
        }
        Message::DisplayCcySet(ccy) => {
            state.base_currency = ccy;
            crate::settings::set_base_currency(ccy.code());
        }
        Message::PrefsEraseAsked => {
            state.prefs_erase_confirm = true;
        }
        Message::PrefsEraseDismissed => {
            state.prefs_erase_confirm = false;
        }
        Message::PrefsEraseConfirmed => {
            if std::mem::take(&mut state.prefs_erase_confirm) {
                wipe_wallet_data();
                state.gate_exists = false;
                forget_everything(state);
                state.reset_settings();
            }
        }
        msg @ (Message::BtcImportWalletClicked
        | Message::BtcCreateWalletClicked
        | Message::BtcGenerateMnemonic
        | Message::BtcCreateSubmitClicked
        | Message::BtcCopyMnemonic
        | Message::BtcCreateCompleted
        | Message::BtcCreateFailed
        | Message::BtcImportModeChanged(_)
        | Message::BtcWord25Chosen(_)
        | Message::BtcScriptTypeChosen(_)
        | Message::BtcImportSubmitClicked
        | Message::BtcImportCompleted
        | Message::BtcImportFailed
        | Message::BtcBackClicked
        | Message::BtcDeleteKey
        | Message::BtcRemoveWallet
        | Message::BtcWalletRemoved
        | Message::BtcCopyAddress
        | Message::BtcBalanceUnitToggled
        | Message::BtcCopyMasterAddress
        | Message::BtcCopyMasterAddressFeedback
        | Message::BtcCopyDetail(_)
        | Message::BtcCopyDetailFeedback
        | Message::BtcSendFeeTierSelected(_)
        | Message::BtcSendCustomToggled
        | Message::BtcSendMaxClicked
        | Message::BtcSendAnchorToggled
        | Message::BtcSendRecipientCleared
        | Message::BtcSendReviewCancelled
        | Message::BtcSendReviewContinued
        | Message::BtcSendContinueClicked
        | Message::BtcSendSubmitClicked
        | Message::BtcSendCompleted
        | Message::BtcSendFailed(_)
        | Message::BtcSendDispatched
        | Message::BtcBumpClicked(_)
        | Message::BtcBumpDismissed
        | Message::BtcBumpFeeTierSelected(_)
        | Message::BtcBumpReviewClicked
        | Message::BtcBumpBack
        | Message::BtcBumpSubmitClicked
        | Message::BtcBumpCompleted
        | Message::BtcBumpFailed(_)
        | Message::BtcCopyMnemonicFeedback
        | Message::BtcReceiveAmountEdit
        | Message::BtcReceiveSet
        | Message::BtcReceiveRemoved
        | Message::BtcReceiveCancelled
        | Message::BtcReceiveDownload
        | Message::BtcReceiveSaved(_)
        | Message::BtcReceiveFlashElapsed(_)
        | Message::BtcReimportConfirm
        | Message::BtcReimportSuccess
        | Message::BtcReimportFailed(_)
        | Message::BtcKeyMgmtRestoreToggled
        | Message::BtcTxSelected(_)
        | Message::BtcTxBack) => return btc::handle(state, msg),
        msg => {
            debug_assert!(
                !format!("{msg:?}").starts_with("Btc"),
                "{msg:?} fell through to the XRP handler — add it to the BTC \
                 arm above. See controller/mod.rs's dispatch list.",
            );
            return xrp::handle(state, msg);
        }
    }
    Task::none()
}

fn after_plain_edit(state: &mut AppState, field: crate::controller::message::PlainField) {
    if field.is_btc() {
        crate::controller::btc::after_plain_edit(state, field);
    } else {
        crate::controller::xrp::after_plain_edit(state, field);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controller::message::{PlainField, SecureField};

    const XRP_PANES: [SecureField; 18] = [
        SecureField::SendPassphrase,
        SecureField::SendBip39,
        SecureField::SendSeed,
        SecureField::CancelPassphrase,
        SecureField::CancelBip39,
        SecureField::CancelSeed,
        SecureField::TradePassphrase,
        SecureField::TradeBip39,
        SecureField::TradeSeed,
        SecureField::EnablePassphrase,
        SecureField::EnableBip39,
        SecureField::EnableSeed,
        SecureField::DisablePassphrase,
        SecureField::DisableBip39,
        SecureField::DisableSeed,
        SecureField::ReimportPassphrase,
        SecureField::ReimportBip39,
        SecureField::ReimportSeed,
    ];

    const BTC_PANES: [SecureField; 9] = [
        SecureField::BtcSendPassphrase,
        SecureField::BtcSendBip39,
        SecureField::BtcSendSeed,
        SecureField::BtcBumpPassphrase,
        SecureField::BtcBumpBip39,
        SecureField::BtcBumpSeed,
        SecureField::BtcReimportPassphrase,
        SecureField::BtcReimportBip39,
        SecureField::BtcReimportSeed,
    ];

    const SETUP: [SecureField; 8] = [
        SecureField::XrpImportSeed,
        SecureField::XrpEncryption,
        SecureField::XrpBip39,
        SecureField::XrpCreateSeed,
        SecureField::BtcImportSeed,
        SecureField::BtcEncryption,
        SecureField::BtcBip39,
        SecureField::BtcCreateSeed,
    ];

    type Text = fn(&mut AppState) -> &mut String;

    fn xrp_text() -> [(PlainField, Text); 9] {
        [
            (PlainField::XrpSendRecipient, |s| &mut s.send_recipient),
            (PlainField::XrpSendAmount, |s| &mut s.send_amount),
            (PlainField::XrpSendFiat, |s| &mut s.send_fiat_amount),
            (PlainField::XrpSendTag, |s| &mut s.send_destination_tag),
            (PlainField::XrpReceiveTag, |s| &mut s.receive_tag_draft),
            (PlainField::XrpReceiveAmount, |s| &mut s.receive_amount_draft),
            (PlainField::TradeAmount, |s| &mut s.trade_amount),
            (PlainField::TradeLimit, |s| &mut s.trade_limit_price),
            (PlainField::TradePairQuery, |s| &mut s.trade_pair_query),
        ]
    }

    fn btc_text() -> [(PlainField, Text); 6] {
        [
            (PlainField::BtcSendRecipient, |s| &mut s.btc_send_recipient),
            (PlainField::BtcSendAmount, |s| &mut s.btc_send_amount),
            (PlainField::BtcSendFiat, |s| &mut s.btc_send_fiat_amount),
            (PlainField::BtcSendFee, |s| &mut s.btc_send_custom),
            (PlainField::BtcBumpFee, |s| &mut s.btc_bump_fee),
            (PlainField::BtcReceiveAmount, |s| &mut s.btc_receive_amount_draft),
        ]
    }

    fn fill(state: &mut AppState, fields: &[SecureField]) {
        for field in fields {
            state.replace_secure_field(*field, "x".to_string());
            assert!(state.secure_field_len(*field) > 0, "{field:?} did not take the text");
        }
    }

    fn type_into(state: &mut AppState, fields: &[(PlainField, Text)]) {
        for (_, text) in fields {
            *text(state) = "1".to_string();
        }
    }

    #[test]
    fn removing_a_wallet_empties_every_form_of_its_chain_only() {
        let mut state = AppState::default();
        fill(&mut state, &XRP_PANES);
        fill(&mut state, &BTC_PANES);
        type_into(&mut state, &xrp_text());
        type_into(&mut state, &btc_text());
        state.key_mgmt_restoring = true;
        state.btc_key_mgmt_restoring = true;
        state.disable_token = Some("RLUSD");

        xrp::forget_wallet(&mut state);
        for field in XRP_PANES {
            assert_eq!(state.secure_field_len(field), 0, "{field:?} survived removing the XRP wallet");
        }
        for (name, text) in xrp_text() {
            assert!(text(&mut state).is_empty(), "{name:?} survived removing the XRP wallet");
        }
        for field in BTC_PANES {
            assert!(state.secure_field_len(field) > 0, "removing the XRP wallet emptied {field:?}");
        }
        for (name, text) in btc_text() {
            assert!(!text(&mut state).is_empty(), "removing the XRP wallet emptied {name:?}");
        }
        assert!(!state.key_mgmt_restoring, "the XRP wallet pane stayed on restore");
        assert!(state.btc_key_mgmt_restoring, "removing the XRP wallet closed BTC's Restore key");
        assert_eq!(state.disable_token, None, "tokens kept the old wallet's remove face");

        btc::forget_wallet(&mut state);
        for field in BTC_PANES {
            assert_eq!(state.secure_field_len(field), 0, "{field:?} survived removing the BTC wallet");
        }
        for (name, text) in btc_text() {
            assert!(text(&mut state).is_empty(), "{name:?} survived removing the BTC wallet");
        }
        assert!(!state.btc_key_mgmt_restoring, "the BTC wallet pane stayed on restore");
    }

    #[test]
    fn each_chain_keeps_its_own_create_phrase() {
        let mut state = AppState::default();
        let _ = btc::handle(&mut state, Message::BtcCreateWalletClicked);
        let _ = btc::handle(&mut state, Message::BtcGenerateMnemonic);
        let btc_words = state.btc_create.mnemonic.as_str().to_owned();
        assert_eq!(btc_words.split_whitespace().count(), 24, "BTC generated no phrase");
        state.btc_create.checked = true;

        let _ = xrp::handle(&mut state, Message::CreateWalletClicked);
        let _ = xrp::handle(&mut state, Message::GenerateMnemonic);
        assert_eq!(state.xrp_create.mnemonic.as_str().split_whitespace().count(), 24, "XRP generated no phrase");
        assert_ne!(state.xrp_create.mnemonic.as_str(), btc_words, "XRP showed BTC's phrase");
        assert_eq!(state.btc_create.mnemonic.as_str(), btc_words, "XRP's create replaced BTC's phrase");
        assert!(state.btc_create.checked, "XRP's create undid BTC's check");

        let _ = xrp::handle(&mut state, Message::BackClicked);
        assert!(state.xrp_create.mnemonic.as_str().is_empty(), "leaving XRP's create kept its phrase");
        assert_eq!(state.btc_create.mnemonic.as_str(), btc_words, "leaving XRP's create emptied BTC's phrase");
        assert!(state.btc_create.checked, "leaving XRP's create undid BTC's check");
    }

    #[test]
    fn a_chain_releases_only_its_own_strength_hold() {
        let both = || {
            let mut state = AppState::default();
            for field in [SecureField::ReimportPassphrase, SecureField::BtcReimportPassphrase] {
                state.replace_secure_field(field, "correct horse battery staple".to_string());
                state.hold_entropy(field);
            }
            state
        };
        let held = |state: &AppState| {
            (state.held_entropy(SecureField::ReimportPassphrase), state.held_entropy(SecureField::BtcReimportPassphrase))
        };

        let mut state = both();
        let (xrp_hold, btc_hold) = held(&state);
        assert!(xrp_hold.is_some_and(|bits| bits > 0.0) && btc_hold.is_some_and(|bits| bits > 0.0), "a hold took nothing");

        xrp::clear_reimport_form(&mut state);
        xrp::reset_setup_form(&mut state);
        assert_eq!(held(&state), (None, btc_hold), "XRP's clears kept their own hold or touched BTC's");

        let mut state = both();
        btc::clear_btc_reimport_form(&mut state);
        btc::reset_setup_form(&mut state);
        assert_eq!(held(&state), (xrp_hold, None), "BTC's clears kept their own hold or touched XRP's");
    }

    #[test]
    fn a_wipe_leaves_no_input_filled() {
        let mut state = AppState::default();
        fill(&mut state, &XRP_PANES);
        fill(&mut state, &BTC_PANES);
        fill(&mut state, &SETUP);
        type_into(&mut state, &xrp_text());
        type_into(&mut state, &btc_text());

        forget_everything(&mut state);

        for field in XRP_PANES.iter().chain(&BTC_PANES).chain(&SETUP) {
            assert_eq!(state.secure_field_len(*field), 0, "{field:?} survived the wipe");
        }
        for (name, text) in xrp_text().into_iter().chain(btc_text()) {
            assert!(text(&mut state).is_empty(), "{name:?} survived the wipe");
        }
    }
}
