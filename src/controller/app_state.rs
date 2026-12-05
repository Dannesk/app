use zeroize::Zeroize;
use crate::channel::ActivityLogState;
use crate::controller::message::{PhraseOp, PlainField, SecureField, SecureOp};
use crate::secure::SecureString;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};


#[derive(Debug, Clone, PartialEq, Default)]
pub enum Tab {
    #[default]
    Balance,
    Xrp,
    Btc,
}


fn byte_index(s: &str, i: usize) -> usize {
    s.char_indices().nth(i).map_or(s.len(), |(b, _)| b)
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum XrpView {
    #[default]
    Menu,
    Import,
    Create,

}


#[derive(Debug, Clone, PartialEq, Default)]
pub enum XrpTokenTab {
    #[default]
    Xrp,
    Token(&'static str),
}

impl XrpTokenTab {
    pub fn code(&self) -> Option<&'static str> {
        match self {
            XrpTokenTab::Xrp => None,
            XrpTokenTab::Token(c) => Some(*c),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReceiveEdit {
    #[default]
    None,
    Amount,
    Tag,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiveFlash {
    Copied,
    TagCopied,
    Saved,
    SaveFailed,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum BtcView {
    #[default]
    Menu,
    Import,
    Create,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BtcFeeTier {
    
    Minimum,
    Low,
    #[default]
    Med,
    High,
    Custom,
}

impl BtcFeeTier {
    pub const ALL: [BtcFeeTier; 5] = [
        BtcFeeTier::Minimum,
        BtcFeeTier::Low,
        BtcFeeTier::Med,
        BtcFeeTier::High,
        BtcFeeTier::Custom,
    ];

    
    pub fn label(self) -> &'static str {
        match self {
            BtcFeeTier::Minimum => "min",
            BtcFeeTier::Low => "low",
            BtcFeeTier::Med => "med",
            BtcFeeTier::High => "high",
            BtcFeeTier::Custom => "custom",
        }
    }

    pub fn index(self) -> Option<usize> {
        match self {
            BtcFeeTier::Minimum => Some(0),
            BtcFeeTier::Low => Some(1),
            BtcFeeTier::Med => Some(2),
            BtcFeeTier::High => Some(3),
            BtcFeeTier::Custom => None,
        }
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BaseCcy {
    #[default]
    Usd,
    Eur,
    Sgd,
    Aud,
}

impl BaseCcy {
   
    pub const ALL: [BaseCcy; 4] = [BaseCcy::Usd, BaseCcy::Eur, BaseCcy::Sgd, BaseCcy::Aud];

    pub fn code(self) -> &'static str {
        match self {
            BaseCcy::Usd => "USD",
            BaseCcy::Eur => "EUR",
            BaseCcy::Sgd => "SGD",
            BaseCcy::Aud => "AUD",
        }
    }

   
    pub fn symbol(self) -> &'static str {
        match self {
            BaseCcy::Usd => "$",
            BaseCcy::Eur => "\u{20ac}",
            BaseCcy::Sgd => "S$",
            BaseCcy::Aud => "A$",
        }
    }

   
    pub fn from_code(s: &str) -> Self {
        match s {
            "EUR" => BaseCcy::Eur,
            "SGD" => BaseCcy::Sgd,
            "AUD" => BaseCcy::Aud,
            _ => BaseCcy::Usd,
        }
    }

}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SendAnchor {
    #[default]
    Amount,
    Fiat,
}

pub use crate::utils::trade::{TradeKind, TradeSide, TradeTif};

#[derive(Debug, Clone, PartialEq)]
pub enum TradeView {
    Ticket,
    Review(Box<crate::utils::trade::TradeQuote>),
    Sign(Box<crate::utils::trade::TradeQuote>),
}

#[derive(Copy, Debug, Clone, PartialEq, Default)]
pub enum ChartPeriod {
    #[default]
    OneHour,
    OneDay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnableInputMode {
    Passphrase,
    Seed,
}

impl EnableInputMode {
  
    pub fn detect(key_deleted: bool, _key_mode: crate::channel::KeyMode) -> Self {
        if key_deleted {
            EnableInputMode::Seed
        } else {
            EnableInputMode::Passphrase
        }
    }
}

pub use crate::wallet::ImportMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupChain {
    Xrp,
    Btc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SetupTask {
    #[default]
    Phrase,
    AddressType,
    Word25,
    Storage,
}

#[derive(Clone)]
pub struct PhraseCheck {
    pub positions: [usize; 3],
    pub options: [[&'static str; 4]; 3],
    pub answered: usize,
}

impl std::fmt::Debug for PhraseCheck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PhraseCheck({} of 3)", self.answered)
    }
}

#[derive(Debug)]
pub struct CreatePhrase {
    pub mnemonic: SecureString,
    pub reveal: bool,
    pub check: Option<PhraseCheck>,
    pub checked: bool,
    pub mismatch: Option<usize>,
}

impl Default for CreatePhrase {
    fn default() -> Self {
        Self { mnemonic: SecureString::input(), reveal: true, check: None, checked: false, mismatch: None }
    }
}

impl CreatePhrase {
    pub fn clear(&mut self) {
        self.mnemonic.clear();
        self.reveal = true;
        self.check = None;
        self.checked = false;
        self.mismatch = None;
    }
}

#[derive(Debug, Clone, Default)]
pub struct PhraseLine {
    pub field: Option<SecureField>,
    pub active: Option<usize>,
    pub lit: usize,
    pub pasted: Option<usize>,
    pub over: Option<usize>,
    pub jumps: u32,
    pub jump_from: usize,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Paper,
    #[serde(alias = "Light")]
    Chalk,
    #[serde(alias = "Dark")]
    Obsidian,
    Graphite,
}

impl Theme {
   
    pub const SELECTABLE: &'static [(Theme, &'static str)] =
        &[(Theme::Paper, "Paper"), (Theme::Chalk, "Chalk"), (Theme::Graphite, "Graphite"), (Theme::Obsidian, "Obsidian")];

    pub fn build(self) -> iced::Theme {
        match self {
            Theme::Paper => crate::utils::theme::paper_theme(),
            Theme::Chalk => crate::utils::theme::chalk_theme(),
            Theme::Obsidian => crate::utils::theme::obsidian_theme(),
            Theme::Graphite => crate::utils::theme::graphite_theme(),
        }
    }

  
    pub fn of(theme: &iced::Theme) -> Theme {
        if theme.to_string().contains("Graphite") {
            Theme::Graphite
        } else if crate::utils::theme::is_dark(theme) {
            Theme::Obsidian
        } else if theme.to_string().contains("Chalk") {
            Theme::Chalk
        } else {
            Theme::Paper
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsView {
    #[default]
    Main,
    Theme,
    Currency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateAsk {
    ShowBalances,
    PinOff,
}

#[derive(Debug)]
pub struct AppState {
    pub selected_tab: Tab,
  
    pub base_currency: BaseCcy,
    pub xrp_view: XrpView,
    pub btc_view: BtcView,
    pub btc_seed_text: SecureString,
    pub btc_seed_reveal: bool,
    pub btc_encryption_input: SecureString,
    pub btc_encryption_reveal: bool,
    pub btc_import_mode: Option<ImportMode>,
    pub btc_bip39_input: SecureString,
    pub btc_bip39_reveal: bool,
    pub btc_word25: Option<bool>,
  
    pub btc_script_type: Option<crate::btc_script_type::BtcScriptType>,
    pub xrp_token_tab: XrpTokenTab,
    pub send_asset_picker_open: bool,
    pub enable_passphrase: SecureString,
    pub enable_passphrase_reveal: bool,
    pub enable_bip39: SecureString,
    pub enable_bip39_reveal: bool,
    pub enable_seed_text: SecureString,
    pub enable_seed_reveal: bool,
    pub enable_error: Option<String>,
    
    pub show_enable: bool,
    pub enable_token: Option<&'static str>,
    pub enable_fee: Option<u64>,
    pub token_details: Option<&'static str>,
    pub xrp_issuer_copied: bool,

    pub disable_token: Option<&'static str>,
    pub disable_fee: Option<u64>,
    pub disable_passphrase: SecureString,
    pub disable_passphrase_reveal: bool,
    pub disable_bip39: SecureString,
    pub disable_bip39_reveal: bool,
    pub disable_seed_text: SecureString,
    pub disable_seed_reveal: bool,
    pub disable_error: Option<String>,

    pub key_mgmt_restoring: bool,
    pub btc_key_mgmt_restoring: bool,
  
    pub reimport_step: u8,
 
    pub reimport_word25: bool,
 
    pub entropy_holds: HashMap<SecureField, f64>,
 
    pub key_purge_requested: bool,
    pub btc_key_purge_requested: bool,

    pub btc_tx_selected: Option<String>,
    pub btc_detail_copied: Option<String>,

    pub remove_wallet_requested: bool,
    pub btc_remove_wallet_requested: bool,
    pub xrp_seed_text: SecureString,
    pub xrp_seed_reveal: bool,
    pub xrp_encryption_input: SecureString,
    pub xrp_encryption_reveal: bool,
    pub xrp_import_mode: Option<ImportMode>,
    pub xrp_bip39_input: SecureString,
    pub xrp_bip39_reveal: bool,
    pub xrp_word25: Option<bool>,
    pub send_step: u8,
    pub send_tab: XrpTokenTab,
    pub send_fee: Option<u64>,
    pub send_recipient: String,
 
    pub send_destination_tag: String,
    pub send_tag_editing: bool,
    pub receive_tag: String,

    pub receive_edit: ReceiveEdit,
    pub receive_tag_draft: String,
    pub receive_amount_draft: String,
    pub receive_asset: XrpTokenTab,
    pub receive_asset_list: bool,
    pub receive_request: Option<(XrpTokenTab, String)>,
    pub receive_flash: Option<(ReceiveFlash, u32)>,
    pub btc_receive_editing: bool,
    pub btc_receive_amount_draft: String,
    pub btc_receive_request: Option<String>,
    pub btc_receive_flash: Option<(ReceiveFlash, u32)>,
    pub receive_flash_seq: u32,

    pub send_amount: String,
    pub send_fiat_amount: String,
    pub send_anchor: SendAnchor,
    pub send_passphrase: SecureString,
    pub send_passphrase_reveal: bool,
    pub send_bip39: SecureString,
    pub send_bip39_reveal: bool,
    pub send_seed_text: SecureString,
    pub send_seed_reveal: bool,
    pub send_error: Option<String>,
    pub send_paste_fault: Option<String>,
    pub xrp_tx_selected: Option<String>,
    pub xrp_detail_copied: Option<String>,
    pub activity_log: Option<ActivityLogState>,
    pub activity_tick: std::time::Instant,
    pub theme: iced::Theme,
    pub hide_balance: bool,
    pub btc_balance_sats: bool,
    pub xrp_copy_feedback: bool,
    pub btc_copy_feedback: bool,
  
    pub btc_master_copy_feedback: bool,
    pub xrp_wallet_copy_feedback: bool,

  
    pub settings_open: bool,
    pub settings_view: SettingsView,
    pub settings_scroll_y: f32,
    pub prefs_erase_confirm: bool,
    pub btc_send_step: u8,
    pub btc_send_recipient: String,
    pub btc_send_amount: String,
    pub btc_send_fiat_amount: String,
    pub btc_send_anchor: SendAnchor,
  
    pub btc_send_fee_tier: BtcFeeTier,
    pub btc_send_custom: String,
    pub btc_send_custom_open: bool,
    pub btc_send_locked: Option<u64>,
    pub btc_send_locked_vsize: Option<u64>,
    pub btc_send_locked_rate: Option<f32>,
    pub btc_send_max_on: bool,
    pub btc_send_passphrase: SecureString,
    pub btc_send_passphrase_reveal: bool,
    pub btc_send_bip39: SecureString,
    pub btc_send_bip39_reveal: bool,
    pub btc_send_seed_text: SecureString,
    pub btc_send_seed_reveal: bool,
   
    pub btc_bump_txid: Option<String>,
    pub btc_bump_fee_tier: BtcFeeTier,
    pub btc_bump_fee: String,
    pub btc_bump_lit: Option<BtcFeeTier>,
    pub btc_bump_fresh: bool,
    pub focus: Option<PlainField>,
    pub focus_seq: u32,
    pub btc_bump_locked: Option<crate::utils::btc_bump::BumpFee>,
    pub btc_bump_passphrase: SecureString,
    pub btc_bump_passphrase_reveal: bool,
    pub btc_bump_bip39: SecureString,
    pub btc_bump_bip39_reveal: bool,
    pub btc_bump_seed_text: SecureString,
    pub btc_bump_seed_reveal: bool,
    pub trade_base: String,
    pub trade_quote: String,
    pub trade_amount: String,
    pub trade_limit_price: String,
    pub trade_figure: PlainField,
    pub trade_mode: Option<TradeKind>,
    pub trade_tif: TradeTif,
    pub trade_side: Option<TradeSide>,

    pub trade_view: TradeView,

    pub trade_pair_list: Option<crate::controller::panes::PaneKind>,

    pub trade_review_fee: Option<u64>,
    pub trade_pair_query: String,
    pub trade_passphrase: SecureString,
    pub trade_passphrase_reveal: bool,
    pub trade_bip39: SecureString,
    pub trade_bip39_reveal: bool,
    pub trade_seed_text: SecureString,
    pub trade_seed_reveal: bool,
    pub cancel_offer_sequence: Option<u32>,
    pub cancel_fee: Option<u64>,
    pub cancel_passphrase: SecureString,
    pub cancel_passphrase_reveal: bool,
    pub cancel_bip39: SecureString,
    pub cancel_bip39_reveal: bool,
    pub cancel_seed_text: SecureString,
    pub cancel_seed_reveal: bool,
    pub cancel_error: Option<String>,
    pub reimport_seed_text: SecureString,
    pub reimport_seed_reveal: bool,
    pub reimport_passphrase: SecureString,
    pub reimport_passphrase_reveal: bool,
    pub reimport_bip39: SecureString,
    pub reimport_bip39_reveal: bool,
    pub reimport_error: Option<String>,
    pub reimport_spinning: bool,
    pub btc_reimport_seed_text: SecureString,
    pub btc_reimport_seed_reveal: bool,
    pub btc_reimport_passphrase: SecureString,
    pub btc_reimport_passphrase_reveal: bool,
    pub btc_reimport_bip39: SecureString,
    pub btc_reimport_bip39_reveal: bool,
    pub btc_reimport_error: Option<String>,
    pub btc_reimport_spinning: bool,
    pub window_width: f32,
    pub window_height: f32,
    pub pin_wallet_identities: Vec<(String, String)>,
    pub gate_unlocked: bool,
    pub gate_exists: bool,
    pub gate_enabled: bool,
    pub gate_choosing: bool,
    pub gate_asking: Option<GateAsk>,
    pub gate_pin_draft: Option<String>,
    pub gate_pin_input: String,
    pub gate_error: Option<String>,
    pub gate_error_at: Option<std::time::Instant>,
    pub gate_wiping: bool,
    pub rate_history_short: HashMap<String, VecDeque<(u64, f32)>>,
    pub rate_history_long: HashMap<String, VecDeque<(u64, f32)>>,
    pub xrp_grid: crate::controller::panes::Grid,
    pub btc_grid: crate::controller::panes::Grid,
    pub ledger_tape: VecDeque<crate::controller::panes::LedgerBar>,
    pub ledger_at: Option<std::time::Instant>,
    pub btc_tip_seen: Option<(u64, Option<std::time::Instant>)>,
    pub socket_laps: Option<(std::time::Instant, u32)>,
    pub btc_behind_peak: Option<u64>,
    pub xrp_setup_task: SetupTask,
    pub btc_setup_task: SetupTask,
    pub xrp_create: CreatePhrase,
    pub btc_create: CreatePhrase,
    pub phrase_line: PhraseLine,
}

impl AppState {
    pub fn create_phrase(&self, chain: SetupChain) -> &CreatePhrase {
        match chain {
            SetupChain::Xrp => &self.xrp_create,
            SetupChain::Btc => &self.btc_create,
        }
    }

    pub fn create_phrase_mut(&mut self, chain: SetupChain) -> &mut CreatePhrase {
        match chain {
            SetupChain::Xrp => &mut self.xrp_create,
            SetupChain::Btc => &mut self.btc_create,
        }
    }

    pub fn scale(&self) -> f32 {
        (self.window_width / 900.0)
            .clamp(1.0, 1.3)
            .min((self.window_height / 800.0).clamp(0.85, 1.3))
            * Self::SCALE_LIFT
    }

    const SCALE_LIFT: f32 = 1.10;

    fn secure_field_mut(&mut self, field: SecureField) -> (&mut SecureString, &mut bool) {
        match field {
            SecureField::SendPassphrase => (&mut self.send_passphrase, &mut self.send_passphrase_reveal),
            SecureField::SendBip39 => (&mut self.send_bip39, &mut self.send_bip39_reveal),
            SecureField::SendSeed => (&mut self.send_seed_text, &mut self.send_seed_reveal),
            SecureField::CancelPassphrase => (&mut self.cancel_passphrase, &mut self.cancel_passphrase_reveal),
            SecureField::CancelBip39 => (&mut self.cancel_bip39, &mut self.cancel_bip39_reveal),
            SecureField::CancelSeed => (&mut self.cancel_seed_text, &mut self.cancel_seed_reveal),
            SecureField::TradePassphrase => (&mut self.trade_passphrase, &mut self.trade_passphrase_reveal),
            SecureField::TradeBip39 => (&mut self.trade_bip39, &mut self.trade_bip39_reveal),
            SecureField::TradeSeed => (&mut self.trade_seed_text, &mut self.trade_seed_reveal),
            SecureField::EnablePassphrase => (&mut self.enable_passphrase, &mut self.enable_passphrase_reveal),
            SecureField::EnableBip39 => (&mut self.enable_bip39, &mut self.enable_bip39_reveal),
            SecureField::EnableSeed => (&mut self.enable_seed_text, &mut self.enable_seed_reveal),
            SecureField::DisablePassphrase => (&mut self.disable_passphrase, &mut self.disable_passphrase_reveal),
            SecureField::DisableBip39 => (&mut self.disable_bip39, &mut self.disable_bip39_reveal),
            SecureField::DisableSeed => (&mut self.disable_seed_text, &mut self.disable_seed_reveal),
            SecureField::ReimportPassphrase => (&mut self.reimport_passphrase, &mut self.reimport_passphrase_reveal),
            SecureField::ReimportBip39 => (&mut self.reimport_bip39, &mut self.reimport_bip39_reveal),
            SecureField::ReimportSeed => (&mut self.reimport_seed_text, &mut self.reimport_seed_reveal),
            SecureField::BtcSendPassphrase => (&mut self.btc_send_passphrase, &mut self.btc_send_passphrase_reveal),
            SecureField::BtcSendBip39 => (&mut self.btc_send_bip39, &mut self.btc_send_bip39_reveal),
            SecureField::BtcSendSeed => (&mut self.btc_send_seed_text, &mut self.btc_send_seed_reveal),
            SecureField::BtcBumpPassphrase => (&mut self.btc_bump_passphrase, &mut self.btc_bump_passphrase_reveal),
            SecureField::BtcBumpBip39 => (&mut self.btc_bump_bip39, &mut self.btc_bump_bip39_reveal),
            SecureField::BtcBumpSeed => (&mut self.btc_bump_seed_text, &mut self.btc_bump_seed_reveal),
            SecureField::BtcReimportPassphrase => (&mut self.btc_reimport_passphrase, &mut self.btc_reimport_passphrase_reveal),
            SecureField::BtcReimportBip39 => (&mut self.btc_reimport_bip39, &mut self.btc_reimport_bip39_reveal),
            SecureField::BtcReimportSeed => (&mut self.btc_reimport_seed_text, &mut self.btc_reimport_seed_reveal),
            SecureField::XrpImportSeed => (&mut self.xrp_seed_text, &mut self.xrp_seed_reveal),
            SecureField::XrpEncryption => (&mut self.xrp_encryption_input, &mut self.xrp_encryption_reveal),
            SecureField::XrpBip39 => (&mut self.xrp_bip39_input, &mut self.xrp_bip39_reveal),
            SecureField::XrpCreateSeed => (&mut self.xrp_create.mnemonic, &mut self.xrp_create.reveal),
            SecureField::BtcCreateSeed => (&mut self.btc_create.mnemonic, &mut self.btc_create.reveal),
            SecureField::BtcImportSeed => (&mut self.btc_seed_text, &mut self.btc_seed_reveal),
            SecureField::BtcEncryption => (&mut self.btc_encryption_input, &mut self.btc_encryption_reveal),
            SecureField::BtcBip39 => (&mut self.btc_bip39_input, &mut self.btc_bip39_reveal),
        }
    }

    pub fn apply_secure_edit(&mut self, field: SecureField, op: SecureOp) {
        let cap = field.char_cap();
        let (buf, reveal) = self.secure_field_mut(field);
        match op {
            SecureOp::Insert(i, c) => {
                if cap.is_none_or(|cap| buf.char_len() < cap) {
                    buf.insert(i, c);
                }
            }
            SecureOp::Remove(i) => buf.remove(i),
            SecureOp::Paste(i, mut text) => {
                if field.is_phrase() {
                    let mut clean = normalise_phrase(&text);
                    buf.insert_str(i, &clean);
                    clean.zeroize();
                } else if let Some(cap) = cap {
                    let room = cap.saturating_sub(buf.char_len());
                    let mut cut: String = text.chars().take(room).collect();
                    buf.insert_str(i, &cut);
                    cut.zeroize();
                } else {
                    buf.insert_str(i, &text);
                }
                text.zeroize();
            }
            SecureOp::ToggleReveal => *reveal = !*reveal,
        }
    }

    pub fn apply_phrase_op(&mut self, field: SecureField, op: PhraseOp) {
        use crate::utils::phrase;
        if self.phrase_line.field != Some(field) {
            self.phrase_line = PhraseLine { field: Some(field), ..PhraseLine::default() };
        }
        match op {
            PhraseOp::Caret(slot) => {
                if self.phrase_line.active != slot {
                    self.phrase_line.active = slot;
                    self.phrase_line.lit = 0;
                }
                return;
            }
            PhraseOp::Lit(n) => {
                self.phrase_line.lit = n;
                return;
            }
            _ => {}
        }
        let (buf, _) = self.secure_field_mut(field);
        let (mut pasted, mut over, mut jump) = (None, None, None);
        match op {
            PhraseOp::Type(k, at, c) => phrase::type_char(buf, k, at, c),
            PhraseOp::Erase(k, at) => phrase::erase(buf, k, at),
            PhraseOp::StepBack(k) => phrase::step_back(buf, k),
            PhraseOp::Take(k, lit, tab) => phrase::take(buf, k, lit, tab),
            PhraseOp::Pick(k, n) => phrase::pick(buf, k, n),
            PhraseOp::Choose(k, n) => {
                phrase::pick(buf, k, n);
                jump = Some(k);
            }
            PhraseOp::Advance => phrase::advance(buf),
            PhraseOp::Replace(k, c) => phrase::replace(buf, k, c),
            PhraseOp::Fill(k, mut text) => {
                let (put, total) = phrase::fill(buf, k, &text);
                text.zeroize();
                if total > phrase::SLOTS {
                    over = Some(total);
                } else if total > 0 {
                    pasted = Some(put);
                }
            }
            PhraseOp::Caret(_) | PhraseOp::Lit(_) => {}
        }
        let line = &mut self.phrase_line;
        line.lit = 0;
        line.pasted = pasted;
        line.over = over;
        if let Some(k) = jump {
            line.jumps = line.jumps.wrapping_add(1);
            line.jump_from = k;
        }
    }

    pub fn forget_phrase_line(&mut self, field: SecureField) {
        if self.phrase_line.field == Some(field) {
            self.phrase_line.pasted = None;
            self.phrase_line.over = None;
            self.phrase_line.lit = 0;
        }
    }

    fn plain_field_mut(&mut self, field: PlainField) -> &mut String {
        match field {
            PlainField::BtcSendRecipient => &mut self.btc_send_recipient,
            PlainField::BtcSendAmount => &mut self.btc_send_amount,
            PlainField::BtcSendFiat => &mut self.btc_send_fiat_amount,
            PlainField::BtcSendFee => &mut self.btc_send_custom,
            PlainField::BtcBumpFee => &mut self.btc_bump_fee,
            PlainField::XrpSendRecipient => &mut self.send_recipient,
            PlainField::XrpSendAmount => &mut self.send_amount,
            PlainField::XrpSendFiat => &mut self.send_fiat_amount,
            PlainField::XrpSendTag => &mut self.send_destination_tag,
            PlainField::XrpReceiveTag => &mut self.receive_tag_draft,
            PlainField::XrpReceiveAmount => &mut self.receive_amount_draft,
            PlainField::BtcReceiveAmount => &mut self.btc_receive_amount_draft,
            PlainField::TradeAmount => &mut self.trade_amount,
            PlainField::TradeLimit => &mut self.trade_limit_price,
            PlainField::TradePairQuery => &mut self.trade_pair_query,
        }
    }

    fn apply_number_edit(&mut self, field: PlainField, op: SecureOp) -> bool {
        let tag = matches!(field, PlainField::XrpSendTag | PlainField::XrpReceiveTag);
        let keep = |s: &str| -> String { s.chars().filter(|c| c.is_ascii_digit() || (!tag && *c == '.')).collect() };
        let fresh = field == PlainField::BtcBumpFee && self.btc_bump_fresh;
        let buf = self.plain_field_mut(field).clone();
        let removing = matches!(op, SecureOp::Remove(_));
        let candidate = match op {
            SecureOp::Insert(_, c) if fresh => keep(&c.to_string()),
            SecureOp::Paste(_, s) if fresh => keep(&s),
            SecureOp::Remove(_) if fresh => String::new(),
            SecureOp::Insert(i, c) => {
                let mut next = buf.clone();
                next.insert_str(byte_index(&buf, i), &keep(&c.to_string()));
                next
            }
            SecureOp::Paste(i, s) => {
                if tag && !s.trim().chars().all(|c| c.is_ascii_digit()) {
                    return false;
                }
                let mut next = buf.clone();
                next.insert_str(byte_index(&buf, i), &keep(&s));
                next
            }
            SecureOp::Remove(i) => {
                if i >= buf.chars().count() {
                    return false;
                }
                let mut next = buf.clone();
                next.remove(byte_index(&buf, i));
                next
            }
            SecureOp::ToggleReveal => return false,
        };
        if (candidate == buf && !fresh) || (fresh && !removing && candidate.is_empty()) {
            return false;
        }
        let typed = if tag {
            crate::ui::managexrp::xrpsend::tag_typed(&candidate)
        } else {
            crate::ui::managebtc::btcsend::rate_typed(&candidate)
        };
        let Some(next) = typed else { return false };
        // if user rewrites figure it puts the caret back at the end
        if next != candidate {
            self.request_focus(field);
        }
        *self.plain_field_mut(field) = next;
        if field == PlainField::BtcBumpFee {
            self.btc_bump_fresh = false;
            self.btc_bump_lit = None;
        }
        true
    }

    pub fn request_focus(&mut self, field: PlainField) {
        self.focus = Some(field);
        self.focus_seq = self.focus_seq.wrapping_add(1);
    }

    pub fn focus_token(&self, field: PlainField) -> Option<u32> {
        (self.focus == Some(field)).then_some(self.focus_seq)
    }

    // The ticket lights the figure pressed last and dims the other.
    pub fn figure_pressed(&mut self, field: PlainField) {
        if matches!(field, PlainField::TradeAmount | PlainField::TradeLimit) {
            self.trade_figure = field;
        }
    }

    pub fn apply_plain_edit(&mut self, field: PlainField, op: SecureOp) -> bool {
        if matches!(field, PlainField::BtcSendFee | PlainField::BtcBumpFee | PlainField::XrpSendTag | PlainField::XrpReceiveTag) {
            return self.apply_number_edit(field, op);
        }
        if matches!(field, PlainField::XrpReceiveAmount | PlainField::BtcReceiveAmount) {
            return self.apply_request_edit(field, op);
        }
        let accepts = |s: &str, at: usize, add: &str| -> bool {
            match field {
                PlainField::BtcSendFee
                | PlainField::BtcBumpFee
                | PlainField::XrpSendTag
                | PlainField::XrpReceiveTag
                | PlainField::XrpReceiveAmount
                | PlainField::BtcReceiveAmount => false,
                PlainField::BtcSendAmount
                | PlainField::BtcSendFiat
                | PlainField::XrpSendAmount
                | PlainField::XrpSendFiat
                | PlainField::TradeAmount
                | PlainField::TradeLimit => {
                    let dots = s.chars().filter(|c| *c == '.').count()
                        + add.chars().filter(|c| *c == '.').count();
                    dots <= 1 && add.chars().all(|c| c.is_ascii_digit() || c == '.')
                }
                PlainField::BtcSendRecipient | PlainField::XrpSendRecipient => {
                    let _ = at;
                    add.chars().all(|c| c.is_ascii_alphanumeric())
                }
                PlainField::TradePairQuery => {
                    add.chars().all(|c| c.is_ascii_alphanumeric() || c == '/' || c == ' ')
                }
            }
        };

        let buf = self.plain_field_mut(field);
        match op {
            SecureOp::Insert(i, c) => {
                let mut b = [0u8; 4];
                if !accepts(buf, i, c.encode_utf8(&mut b)) {
                    return false;
                }
                let at = byte_index(buf, i);
                buf.insert(at, c);
                true
            }
            SecureOp::Remove(i) => {
                if i >= buf.chars().count() {
                    return false;
                }
                let at = byte_index(buf, i);
                buf.remove(at);
                true
            }
            SecureOp::Paste(i, text) => {
                let clean: String = text
                    .chars()
                    .filter(|c| {
                        let mut b = [0u8; 4];
                        accepts(buf, i, c.encode_utf8(&mut b))
                    })
                    .collect();
                if clean.is_empty() {
                    return false;
                }
                let at = byte_index(buf, i);
                buf.insert_str(at, &clean);
                true
            }
            SecureOp::ToggleReveal => false,
        }
    }

    fn apply_request_edit(&mut self, field: PlainField, op: SecureOp) -> bool {
        let (places, digits) = if field == PlainField::BtcReceiveAmount { (8, 16) } else { (6, 15) };
        let keep = |s: &str| -> String { s.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect() };
        let buf = self.plain_field_mut(field).clone();
        let candidate = match op {
            SecureOp::Insert(i, c) => {
                let mut next = buf.clone();
                next.insert_str(byte_index(&buf, i), &keep(&c.to_string()));
                next
            }
            SecureOp::Paste(i, s) => {
                let mut next = buf.clone();
                next.insert_str(byte_index(&buf, i), &keep(&s));
                next
            }
            SecureOp::Remove(i) => {
                if i >= buf.chars().count() {
                    return false;
                }
                let mut next = buf.clone();
                next.remove(byte_index(&buf, i));
                next
            }
            SecureOp::ToggleReveal => return false,
        };
        let (int, frac) = candidate.split_once('.').unwrap_or((&candidate, ""));
        let fits = frac.bytes().all(|b| b.is_ascii_digit())
            && frac.len() <= places
            && int.trim_start_matches('0').len() + frac.len() <= digits;
        if candidate == buf || !fits {
            return false;
        }
        *self.plain_field_mut(field) = candidate;
        true
    }

    pub fn replace_plain_field(&mut self, field: PlainField, text: String) {
        self.plain_field_mut(field).clear();
        self.apply_plain_edit(field, SecureOp::Paste(0, text));
    }

    pub fn hold_entropy(&mut self, field: SecureField) {
        let bits = {
            let (buf, _) = self.secure_field_mut(field);
            crate::utils::entropy::bits(buf.as_str().trim())
        };
        self.entropy_holds.insert(field, bits);
    }

    pub fn held_entropy(&self, field: SecureField) -> Option<f64> {
        self.entropy_holds.get(&field).copied()
    }

    pub fn release_entropy(&mut self, field: SecureField) {
        self.entropy_holds.remove(&field);
    }

    pub fn reset_settings(&mut self) {
        let (theme, hide_balance, base_currency, btc_balance_sats) = load_settings();
        self.theme = theme;
        self.hide_balance = hide_balance;
        self.base_currency = base_currency;
        self.btc_balance_sats = btc_balance_sats;
        self.gate_enabled = crate::gate::enabled();
        self.xrp_grid = crate::controller::panes::Grid::load(crate::controller::panes::Chain::Xrp, crate::controller::panes::XRP_KEY).unwrap_or_default();
        self.btc_grid = crate::controller::panes::Grid::load(crate::controller::panes::Chain::Btc, crate::controller::panes::BTC_KEY)
            .unwrap_or_else(|| crate::controller::panes::Grid::new(crate::controller::panes::Chain::Btc));
        crate::controller::xrp::clear_trade_pair(self);
        crate::controller::xrp::ensure_trade_pair(self);
    }

    pub fn secure_field_len(&mut self, field: SecureField) -> usize {
        self.secure_field_mut(field).0.char_len()
    }

    pub fn replace_secure_field(&mut self, field: SecureField, mut text: String) {
        let cap = field.char_cap();
        let (buf, _) = self.secure_field_mut(field);
        buf.clear();
        if field.is_phrase() {
            let mut clean = normalise_phrase(&text);
            buf.insert_str(0, &clean);
            clean.zeroize();
        } else if let Some(cap) = cap {
            let mut cut: String = text.trim().chars().take(cap).collect();
            buf.insert_str(0, &cut);
            cut.zeroize();
        } else {
            buf.insert_str(0, text.trim());
        }
        text.zeroize();
    }
}

fn normalise_phrase(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

impl Default for AppState {
    fn default() -> Self {
        let (theme, hide_balance, base_currency, btc_balance_sats) = load_settings();
        let gate_enabled = crate::gate::enabled();
        let mut app = Self {
            selected_tab: Tab::default(),
            base_currency,
            xrp_view: XrpView::default(),
            btc_view: BtcView::default(),
            btc_seed_text: SecureString::input(),
            btc_seed_reveal: true,
            btc_encryption_input: SecureString::input(),
            btc_encryption_reveal: false,
            btc_import_mode: None,
            btc_bip39_input: SecureString::input(),
            btc_bip39_reveal: false,
            btc_word25: None,
            btc_script_type: None,
            xrp_token_tab: XrpTokenTab::default(),
            send_asset_picker_open: false,
            enable_passphrase: SecureString::input(),
            enable_passphrase_reveal: false,
            enable_bip39: SecureString::input(),
            enable_bip39_reveal: false,
            enable_seed_text: SecureString::input(),
            enable_seed_reveal: true,
            enable_error: None,
            show_enable: false,
            enable_token: None,
            enable_fee: None,
            token_details: None,
            xrp_issuer_copied: false,
            disable_token: None,
            disable_fee: None,
            disable_passphrase: SecureString::input(),
            disable_passphrase_reveal: false,
            disable_bip39: SecureString::input(),
            disable_bip39_reveal: false,
            disable_seed_text: SecureString::input(),
            disable_seed_reveal: true,
            disable_error: None,
            key_mgmt_restoring: false,
            btc_key_mgmt_restoring: false,
            reimport_step: 0,
            reimport_word25: false,
            entropy_holds: HashMap::new(),
            key_purge_requested: false,
            btc_key_purge_requested: false,
            btc_tx_selected: None,
            btc_detail_copied: None,
            remove_wallet_requested: false,
            btc_remove_wallet_requested: false,
            xrp_seed_text: SecureString::input(),
            xrp_seed_reveal: true,
            xrp_encryption_input: SecureString::input(),
            xrp_encryption_reveal: false,
            xrp_import_mode: None,
            xrp_bip39_input: SecureString::input(),
            xrp_bip39_reveal: false,
            xrp_word25: None,
            send_step: 0,
            send_tab: XrpTokenTab::Xrp,
            send_fee: None,
            send_recipient: String::new(),
            send_destination_tag: String::new(),
            send_tag_editing: false,
            receive_tag: String::new(),
            receive_edit: ReceiveEdit::None,
            receive_tag_draft: String::new(),
            receive_amount_draft: String::new(),
            receive_asset: XrpTokenTab::Xrp,
            receive_asset_list: false,
            receive_request: None,
            receive_flash: None,
            btc_receive_editing: false,
            btc_receive_amount_draft: String::new(),
            btc_receive_request: None,
            btc_receive_flash: None,
            receive_flash_seq: 0,
            send_amount: String::new(),
            send_fiat_amount: String::new(),
            send_anchor: SendAnchor::Amount,
            send_passphrase: SecureString::input(),
            send_passphrase_reveal: false,
            send_bip39: SecureString::input(),
            send_bip39_reveal: false,
            send_seed_text: SecureString::input(),
            send_seed_reveal: true,
            send_error: None,
            send_paste_fault: None,
            xrp_tx_selected: None,
            xrp_detail_copied: None,
            activity_log: None,
            activity_tick: std::time::Instant::now(),
            theme,
            hide_balance,
            btc_balance_sats,
            xrp_copy_feedback: false,
            btc_copy_feedback: false,
            btc_master_copy_feedback: false,
            xrp_wallet_copy_feedback: false,
            settings_open: false,
            settings_view: SettingsView::Main,
            settings_scroll_y: 0.0,
            prefs_erase_confirm: false,
            btc_send_step: 0,
            btc_send_recipient: String::new(),
            btc_send_amount: String::new(),
            btc_send_fiat_amount: String::new(),
            btc_send_anchor: SendAnchor::Amount,
            btc_send_fee_tier: BtcFeeTier::Med,
            btc_send_custom: String::new(),
            btc_send_custom_open: false,
            btc_send_locked: None,
            btc_send_locked_vsize: None,
            btc_send_locked_rate: None,
            btc_send_max_on: false,
            btc_send_passphrase: SecureString::input(),
            btc_send_passphrase_reveal: false,
            btc_bump_txid: None,
            btc_bump_fee_tier: BtcFeeTier::default(),
            btc_bump_fee: String::new(),
            btc_bump_lit: None,
            btc_bump_fresh: false,
            focus: None,
            focus_seq: 0,
            btc_bump_locked: None,
            btc_bump_passphrase: SecureString::input(),
            btc_bump_passphrase_reveal: false,
            btc_bump_bip39: SecureString::input(),
            btc_bump_bip39_reveal: false,
            btc_bump_seed_text: SecureString::input(),
            btc_bump_seed_reveal: true,
            btc_send_bip39: SecureString::input(),
            btc_send_bip39_reveal: false,
            btc_send_seed_text: SecureString::input(),
            btc_send_seed_reveal: true,
            trade_base: String::new(),
            trade_quote: String::new(),
            trade_amount: String::new(),
            trade_limit_price: String::new(),
            trade_figure: PlainField::TradeAmount,
            trade_mode: Some(TradeKind::Market),
            trade_tif: TradeTif::Gtc,
            trade_side: Some(TradeSide::Buy),
            trade_view: TradeView::Ticket,
            trade_pair_list: None,
            trade_review_fee: None,
            trade_pair_query: String::new(),
            trade_passphrase: SecureString::input(),
            trade_passphrase_reveal: false,
            trade_bip39: SecureString::input(),
            trade_bip39_reveal: false,
            trade_seed_text: SecureString::input(),
            trade_seed_reveal: true,
            cancel_offer_sequence: None,
            cancel_fee: None,
            cancel_passphrase: SecureString::input(),
            cancel_passphrase_reveal: false,
            cancel_bip39: SecureString::input(),
            cancel_bip39_reveal: false,
            cancel_seed_text: SecureString::input(),
            cancel_seed_reveal: true,
            cancel_error: None,
            reimport_seed_text: SecureString::input(),
            reimport_seed_reveal: true,
            reimport_passphrase: SecureString::input(),
            reimport_passphrase_reveal: false,
            reimport_bip39: SecureString::input(),
            reimport_bip39_reveal: false,
            reimport_error: None,
            reimport_spinning: false,
            btc_reimport_seed_text: SecureString::input(),
            btc_reimport_seed_reveal: true,
            btc_reimport_passphrase: SecureString::input(),
            btc_reimport_passphrase_reveal: false,
            btc_reimport_bip39: SecureString::input(),
            btc_reimport_bip39_reveal: false,
            btc_reimport_error: None,
            btc_reimport_spinning: false,
            window_width: 900.0,
            window_height: 800.0,
            xrp_grid: crate::controller::panes::Grid::load(crate::controller::panes::Chain::Xrp, crate::controller::panes::XRP_KEY).unwrap_or_default(),
            btc_grid: crate::controller::panes::Grid::load(crate::controller::panes::Chain::Btc, crate::controller::panes::BTC_KEY)
                .unwrap_or_else(|| crate::controller::panes::Grid::new(crate::controller::panes::Chain::Btc)),
            ledger_tape: VecDeque::new(),
            ledger_at: None,
            btc_tip_seen: None,
            socket_laps: None,
            btc_behind_peak: None,
            xrp_setup_task: SetupTask::default(),
            btc_setup_task: SetupTask::default(),
            xrp_create: CreatePhrase::default(),
            btc_create: CreatePhrase::default(),
            phrase_line: PhraseLine::default(),
            pin_wallet_identities: load_pin_wallet_identities(),
            gate_unlocked: !gate_enabled,
            gate_exists: crate::gate::exists(),
            gate_enabled,
            gate_choosing: false,
            gate_asking: None,
            gate_pin_draft: None,
            gate_pin_input: String::new(),
            gate_error: None,
            gate_error_at: None,
            gate_wiping: false,
            rate_history_short: HashMap::new(),
            rate_history_long: HashMap::new(),
        };
        crate::controller::xrp::restore_trade_pair(&mut app);
        crate::controller::xrp::ensure_trade_pair(&mut app);
        crate::controller::xrp::restore_receive_tag(&mut app);
        app
    }
}

fn load_pin_wallet_identities() -> Vec<(String, String)> {
    use crate::bridge::json_storage;
    use serde_json::Value;

    let truncate = |addr: &str| -> String {
        if addr.len() <= 8 { return addr.to_string(); }
        let tail = addr.char_indices().rev().nth(3).map(|(i, _)| &addr[i..]).unwrap_or(&addr[addr.len()-4..]);
        format!("{}…{}", &addr[..4], tail)
    };

    let mut ids = Vec::new();
    if let Ok(json) = json_storage::read_json::<Value>("xrp.json") {
        if let Some(addr) = json.get("address").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            ids.push(("XRP".to_string(), truncate(addr)));
        }
    }
    if let Ok(json) = json_storage::read_json::<Value>("btc.json") {
        if let Some(addr) = json.get("address").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            ids.push(("BTC".to_string(), truncate(addr)));
        }
    }
    ids
}

fn load_settings() -> (iced::Theme, bool, BaseCcy, bool) {
    let s = crate::channel::CHANNEL.settings_rx.borrow().clone();
    let theme = serde_json::from_value::<Theme>(serde_json::Value::String(s.theme)).unwrap_or(Theme::Paper);
    (theme.build(), s.is_hidden, BaseCcy::from_code(&s.base_currency), s.btc_sats)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_25th_word_stops_at_its_cap() {
        use crate::controller::message::WORD25_MAX;
        let mut state = AppState::default();
        let long: String = "x".repeat(WORD25_MAX + 20);

        state.replace_secure_field(SecureField::XrpBip39, long.clone());
        assert_eq!(state.xrp_bip39_input.char_len(), WORD25_MAX);
        state.apply_secure_edit(SecureField::XrpBip39, SecureOp::Insert(WORD25_MAX, 'y'));
        assert_eq!(state.xrp_bip39_input.char_len(), WORD25_MAX, "a keystroke got past the cap");
        state.apply_secure_edit(SecureField::XrpBip39, SecureOp::Remove(0));
        state.apply_secure_edit(SecureField::XrpBip39, SecureOp::Paste(0, "abc".to_string()));
        assert_eq!(state.xrp_bip39_input.char_len(), WORD25_MAX, "a paste was not cut to fit");

        state.replace_secure_field(SecureField::SendBip39, long.clone());
        assert_eq!(state.send_bip39.char_len(), WORD25_MAX + 20, "the signing field must stay unbounded");

        use crate::controller::message::KEY_MAX;
        let key_fields: [(SecureField, fn(&AppState) -> usize); 2] = [
            (SecureField::XrpEncryption, |s| s.xrp_encryption_input.char_len()),
            (SecureField::BtcEncryption, |s| s.btc_encryption_input.char_len()),
        ];
        for (field, len) in key_fields {
            state.replace_secure_field(field, long.clone());
            assert_eq!(len(&state), KEY_MAX, "{field:?} overfilled on replace");
            state.apply_secure_edit(field, SecureOp::Insert(KEY_MAX, 'y'));
            assert_eq!(len(&state), KEY_MAX, "{field:?} let a keystroke past the cap");
            state.apply_secure_edit(field, SecureOp::Remove(0));
            state.apply_secure_edit(field, SecureOp::Paste(0, "abc".to_string()));
            assert_eq!(len(&state), KEY_MAX, "{field:?} did not cut a paste to fit");
        }
        state.replace_secure_field(SecureField::SendPassphrase, long.clone());
        assert_eq!(state.send_passphrase.char_len(), WORD25_MAX + 20, "the signing key must stay unbounded");
    }

    #[test]
    fn a_messy_phrase_lands_exactly_as_a_clean_one() {
        let clean = "abandon abandon ability able about above absent absorb \
                     abstract absurd abuse access accident account accuse \
                     achieve acid acoustic acquire across act action actor \
                     actress";
        for messy in [
            format!(" {clean}"),
            format!("{clean} "),
            format!("\n\t{clean}\r\n"),
            clean.replace("ability able", "ability  able"),
            clean.replace("absorb abstract", "absorb\nabstract"),
        ] {
            assert_eq!(normalise_phrase(&messy), clean, "{messy:?} did not normalise");
        }
        assert_eq!(normalise_phrase(clean), clean);
    }

    #[test]
    fn only_phrase_fields_are_normalised() {
        for f in [
            SecureField::XrpImportSeed,
            SecureField::BtcImportSeed,
            SecureField::ReimportSeed,
            SecureField::BtcReimportSeed,
            SecureField::XrpCreateSeed,
            SecureField::BtcCreateSeed,
            SecureField::SendSeed,
        ] {
            assert!(f.is_phrase(), "{f:?} holds a phrase");
        }
        for f in [
            SecureField::XrpEncryption,
            SecureField::BtcEncryption,
            SecureField::ReimportPassphrase,
            SecureField::ReimportBip39,
            SecureField::XrpBip39,
        ] {
            assert!(!f.is_phrase(), "{f:?} is not a phrase — its spaces are content");
        }
    }
}
