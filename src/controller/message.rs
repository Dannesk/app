use crate::controller::app_state::{
    BaseCcy, BtcFeeTier, ImportMode, SettingsView, SetupChain, SetupTask, Tab, TradeSide, XrpTokenTab,
};
use crate::channel::ActivityLogState;


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SecureField {
    SendPassphrase,
    SendBip39,
    SendSeed,
    CancelPassphrase,
    CancelBip39,
    CancelSeed,
    TradePassphrase,
    TradeBip39,
    TradeSeed,
    EnablePassphrase,
    EnableBip39,
    EnableSeed,
    DisablePassphrase,
    DisableBip39,
    DisableSeed,
    ReimportPassphrase,
    ReimportBip39,
    ReimportSeed,
    BtcSendPassphrase,
    BtcSendBip39,
    BtcSendSeed,
    BtcBumpPassphrase,
    BtcBumpBip39,
    BtcBumpSeed,
    BtcReimportPassphrase,
    BtcReimportBip39,
    BtcReimportSeed,
    XrpImportSeed,
    XrpEncryption,
    XrpBip39,
    XrpCreateSeed,
    BtcImportSeed,
    BtcEncryption,
    BtcBip39,
    BtcCreateSeed,
}

impl SecureField {
    pub fn is_phrase(self) -> bool {
        matches!(
            self,
            Self::SendSeed
                | Self::CancelSeed
                | Self::TradeSeed
                | Self::EnableSeed
                | Self::DisableSeed
                | Self::ReimportSeed
                | Self::BtcSendSeed
                | Self::BtcBumpSeed
                | Self::BtcReimportSeed
                | Self::XrpImportSeed
                | Self::BtcImportSeed
                | Self::XrpCreateSeed
                | Self::BtcCreateSeed
        )
    }
}

pub const WORD25_MAX: usize = 50;

pub const KEY_MAX: usize = 50;

impl SecureField {
    pub fn char_cap(self) -> Option<usize> {
        match self {
            Self::XrpBip39 | Self::BtcBip39 => Some(WORD25_MAX),
            Self::XrpEncryption | Self::BtcEncryption => Some(KEY_MAX),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum SecureOp {
    Insert(usize, char),
    Remove(usize),
    Paste(usize, String),
    ToggleReveal,
}

#[derive(Clone)]
pub enum PhraseOp {
    Caret(Option<usize>),
    Lit(usize),
    Type(usize, usize, char),
    Erase(usize, usize),
    StepBack(usize),
    Take(usize, usize, bool),
    Pick(usize, usize),
    Choose(usize, usize),
    Advance,
    Replace(usize, Option<char>),
    Fill(usize, String),
}

impl std::fmt::Debug for PhraseOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Caret(slot) => write!(f, "Caret({slot:?})"),
            Self::Lit(n) => write!(f, "Lit({n})"),
            Self::Type(k, at, _) => write!(f, "Type({k}, {at})"),
            Self::Erase(k, at) => write!(f, "Erase({k}, {at})"),
            Self::StepBack(k) => write!(f, "StepBack({k})"),
            Self::Take(k, lit, tab) => write!(f, "Take({k}, {lit}, {tab})"),
            Self::Pick(k, n) => write!(f, "Pick({k}, {n})"),
            Self::Choose(k, n) => write!(f, "Choose({k}, {n})"),
            Self::Advance => f.write_str("Advance"),
            Self::Replace(k, _) => write!(f, "Replace({k})"),
            Self::Fill(k, _) => write!(f, "Fill({k})"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagPane {
    Send,
    Receive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlainField {
    BtcSendRecipient,
    BtcSendAmount,
    BtcSendFiat,
    BtcSendFee,
    BtcBumpFee,
    XrpSendRecipient,
    XrpSendAmount,
    XrpSendFiat,
    XrpSendTag,
    XrpReceiveTag,
    XrpReceiveAmount,
    BtcReceiveAmount,
    TradeAmount,
    TradeLimit,
    TradePairQuery,
}

impl PlainField {
    pub fn is_btc(self) -> bool {
        matches!(
            self,
            Self::BtcSendRecipient
                | Self::BtcSendAmount
                | Self::BtcSendFiat
                | Self::BtcSendFee
                | Self::BtcBumpFee
                | Self::BtcReceiveAmount
        )
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Sync,
    SystemFontsIndexed,
    FirstFrame,
    SecureEdit(SecureField, SecureOp),
    Phrase(SecureField, PhraseOp),
    SetupTaskOpened(SetupChain, SetupTask),
    SetupCheckStarted(SetupChain),
    SetupCheckPicked(SetupChain, usize),
    SecureClearRequested(SecureField),
    PlainEdit(PlainField, SecureOp),
    FocusField(PlainField),
    FieldClicked(PlainField),
    PlainPasteRequested(PlainField),
    PlainPasted(PlainField, Option<String>),
    GateDigit(char),
    GateBackspace,
    GateBack,
    GatePinSubmitted,
    GateEnabledToggled(bool),
    GateCancelled,
    GateWipeDone,
    TabChanged(Tab),
    ImportWalletClicked,
    CreateWalletClicked,
    GenerateMnemonic,
    ImportModeChanged(ImportMode),
    Word25Chosen(bool),
    ImportSubmitClicked,
    ImportCompleted,
    ImportFailed,
    ActivityChanged(Option<ActivityLogState>),
    ActivityTick(std::time::Instant),
    SocketChanged(crate::channel::Socket),
    ActivityDismiss,
    BackClicked,
    DeleteXrpKey,
    RemoveXrpWallet,
    XrpWalletRemoved,
    CopyAddress,
    WalletCopyAddress,
    WalletCopyAddressFeedback,
    CopyMnemonic,
    FocusNext,
    XrpTokenTabChanged(XrpTokenTab),
    SendAssetPickerToggled,
    TagEdit(TagPane),
    SendTagLeft,
    SendTagCleared,
    ReceiveAmountEdit,
    ReceiveAssetListToggled,
    ReceiveAssetPicked(XrpTokenTab),
    ReceiveSet,
    ReceiveRemoved,
    ReceiveCancelled,
    CopyReceiveTag,
    ReceiveDownload,
    ReceiveSaved(bool),
    ReceiveFlashElapsed(u32),
    EnableTokenClicked(&'static str),
    EnableDismissed,
    EnableSubmitClicked,
    TokenDetailsClicked(&'static str),
    TokenDetailsDismissed,
    CopyIssuerAddress(&'static str),
    CopyIssuerAddressFeedback,
    DisableTokenClicked(&'static str),
    DisableDismissed,
    DisableSubmitClicked,
    SendMaxClicked,
    TradeMaxClicked,
    SendContinueClicked,
    SendReviewCancelled,
    SendReviewContinued,
    SendAnchorToggled,
    SendRecipientCleared,
    SendSubmitClicked,
    SendCompleted,
    SendFailed(String),
    XrpTxSelected(String),
    XrpTxBack,
    XrpCopyDetail(String),
    XrpCopyDetailFeedback,
    HistoryLoadMore(crate::channel::HistoryList),
    CreateSubmitClicked,
    CreateCompleted,
    ThemeSet(crate::controller::app_state::Theme),
    ToggleHideBalance,
    DisplayCcySet(BaseCcy),
    OpenSettings,
    CloseSettings,
    SettingsShow(SettingsView),
    SettingsScrolled(f32),
    BtcImportWalletClicked,
    BtcCreateWalletClicked,
    BtcGenerateMnemonic,
    BtcImportModeChanged(ImportMode),
    BtcWord25Chosen(bool),
    BtcScriptTypeChosen(crate::btc_script_type::BtcScriptType),
    BtcImportSubmitClicked,
    BtcImportCompleted,
    BtcImportFailed,
    BtcCreateSubmitClicked,
    BtcCopyMnemonic,
    BtcCreateCompleted,
    BtcCreateFailed,
    BtcBackClicked,
    BtcDeleteKey,
    BtcRemoveWallet,
    BtcWalletRemoved,
    BtcCopyAddress,
    BtcReceiveAmountEdit,
    BtcReceiveSet,
    BtcReceiveRemoved,
    BtcReceiveCancelled,
    BtcReceiveDownload,
    BtcReceiveSaved(bool),
    BtcReceiveFlashElapsed(u32),
    BtcBalanceUnitToggled,
    EscapeDismiss,
    BtcSendFeeTierSelected(BtcFeeTier),
    BtcSendCustomToggled,
    BtcSendMaxClicked,
    BtcSendAnchorToggled,
    BtcSendRecipientCleared,
    BtcSendReviewCancelled,
    BtcSendReviewContinued,
    BtcSendDispatched,
    BtcSendContinueClicked,
    BtcSendSubmitClicked,
    BtcSendCompleted,
    BtcSendFailed(String),
    BtcBumpClicked(String),
    BtcBumpDismissed,
    BtcBumpFeeTierSelected(BtcFeeTier),
    BtcBumpReviewClicked,
    BtcBumpBack,
    BtcBumpSubmitClicked,
    BtcBumpCompleted,
    BtcBumpFailed(String),
    CopyMnemonicFeedback,
    BtcCopyMnemonicFeedback,
    BtcCopyMasterAddress,
    BtcCopyMasterAddressFeedback,
    WindowResized(f32, f32),
    Grid(crate::controller::panes::GridMsg),
    BtcGrid(crate::controller::panes::GridMsg),
    GridShortcut(crate::controller::panes::GridMsg),
    TradeSideSet(TradeSide),
    TradeTifSet(crate::controller::app_state::TradeTif),
    TradePairSelected(String, String),
    TradeMarketSelected,
    TradeLimitSelected,
    TradePairSwapped,
    TradeReviewPressed,
    TradeReviewContinued,
    TradeReviewCancelled,
    TradeBookPriceClicked(String),
    TradeSubmitClicked,
    TradeCompleted,
    CancelOrderClicked(u32),
    CancelDismissed,
    CancelSubmitClicked,
    CancelCompleted,
    PrefsEraseAsked,
    PrefsEraseDismissed,
    PrefsEraseConfirmed,
    RateHistoryReceived(crate::channel::RateHistoryMap),
    RateHistoryLongReceived(crate::channel::RateHistoryMap),
    ReimportNext,
    ReimportBack,
    ReimportWord25Chosen(bool),
    ReimportConfirm,
    ReimportSuccess,
    ReimportFailed(String),
    KeyMgmtRestoreToggled,
    BtcKeyMgmtRestoreToggled,
    BtcReimportConfirm,
    BtcReimportSuccess,
    BtcReimportFailed(String),
    BtcTxSelected(String),
    BtcTxBack,
    BtcCopyDetail(String),
    BtcCopyDetailFeedback,
}