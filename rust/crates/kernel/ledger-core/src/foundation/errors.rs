//! Every way the kernel refuses a record. Errors name what is wrong and where, never an amount or a secret.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerError {
    /// Text that is not an identifier of its kind.
    Unreadable { what: &'static str, said: String },
    /// An entry needs at least two lines.
    TooFewLines,
    /// An entry needs the day it counts in the books.
    NoDay,
    /// A line that is not one debit or one credit above zero, with its place in the entry, counted from 1.
    LineNotSingleSided { line: usize },
    /// A line with an amount below zero.
    NegativeAmount { line: usize },
    /// A line whose currency is not three capital letters.
    UnreadableCurrency { line: usize },
    /// An amount with a nonzero digit past the journal's six places. It is refused, never rounded.
    TooManyPlaces { line: usize },
    /// Debits and credits differ in a currency.
    Unbalanced { currency: String },
    /// A record names another Book than the one it is posted to.
    ScopeMismatch { expected: String, found: String },
    /// An operation already posted with other content. The first stands; this one is refused.
    ConflictingRepeat { operation: String },
    /// An entry id already used by another entry.
    DuplicateEntry { entry: String },
    /// A reversal that is not the exact mirror of the entry it names, with why.
    ReversalMismatch(String),
    /// The entry named already has its one reversal.
    AlreadyReversed { entry: String },
    /// The entry a reversal names is not held.
    UnknownOriginal { entry: String },
    /// Part of an entry cannot be reversed: reverse the whole entry and post a new one.
    PartialReversalUnsupported,
    /// A format the kernel does not know. An unknown version is never read as the latest.
    UnsupportedVersion(String),
    /// Two values under one key where only one may be.
    DuplicateKey { key: String },
    /// The caller's budget ran out. Nothing partial is returned, and it is never a pass.
    BudgetExhausted,
    /// A link in a history that does not hold, with the sequence where it broke and why.
    ChainBroken { sequence: u64, why: String },
    /// A kept balance that differs from the entries it claims to sum.
    BalanceDiscrepancy { account: String, currency: String },
    /// Two views that agree in figures but not in which entries they cover.
    CoverageMismatch,
    /// Entries that do not start where a kept balance ended.
    IncomparableCut,
    /// A signature was found valid, but over other bytes than this checkpoint's.
    SignatureNotOverThisCheckpoint,
}

impl LedgerError {
    /// A word for programs. It never changes.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unreadable { .. } => "ledger.unreadable",
            Self::TooFewLines => "ledger.too_few_lines",
            Self::NoDay => "ledger.no_day",
            Self::LineNotSingleSided { .. } => "ledger.line_not_single_sided",
            Self::NegativeAmount { .. } => "ledger.negative_amount",
            Self::UnreadableCurrency { .. } => "ledger.unreadable_currency",
            Self::TooManyPlaces { .. } => "ledger.too_many_places",
            Self::Unbalanced { .. } => "ledger.unbalanced",
            Self::ScopeMismatch { .. } => "ledger.scope_mismatch",
            Self::ConflictingRepeat { .. } => "ledger.conflicting_repeat",
            Self::DuplicateEntry { .. } => "ledger.duplicate_entry",
            Self::ReversalMismatch(_) => "ledger.reversal_mismatch",
            Self::AlreadyReversed { .. } => "ledger.already_reversed",
            Self::UnknownOriginal { .. } => "ledger.unknown_original",
            Self::PartialReversalUnsupported => "ledger.partial_reversal_unsupported",
            Self::UnsupportedVersion(_) => "ledger.unsupported_version",
            Self::DuplicateKey { .. } => "ledger.duplicate_key",
            Self::BudgetExhausted => "ledger.budget_exhausted",
            Self::ChainBroken { .. } => "ledger.chain_broken",
            Self::BalanceDiscrepancy { .. } => "ledger.balance_discrepancy",
            Self::CoverageMismatch => "ledger.coverage_mismatch",
            Self::IncomparableCut => "ledger.incomparable_cut",
            Self::SignatureNotOverThisCheckpoint => "ledger.signature_not_over_this_checkpoint",
        }
    }
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { what, said } => write!(f, "{said:?} is not {what}"),
            Self::TooFewLines => write!(f, "an entry needs at least two lines"),
            Self::NoDay => write!(f, "an entry needs the day it counts in the books"),
            Self::LineNotSingleSided { line } => write!(
                f,
                "line {line} must be a debit or a credit above zero, not both or neither"
            ),
            Self::NegativeAmount { line } => write!(f, "line {line} has an amount below zero"),
            Self::UnreadableCurrency { line } => {
                write!(f, "line {line} has no three-letter currency")
            }
            Self::TooManyPlaces { line } => write!(
                f,
                "line {line} has a digit past six decimal places; it is refused, not rounded"
            ),
            Self::Unbalanced { currency } => {
                write!(f, "the debits and credits in {currency} differ")
            }
            Self::ScopeMismatch { expected, found } => {
                write!(f, "this is {found}'s, not {expected}'s")
            }
            Self::ConflictingRepeat { operation } => {
                write!(
                    f,
                    "operation {operation} was already posted with other content; the first stands"
                )
            }
            Self::DuplicateEntry { entry } => write!(f, "entry {entry} is already held"),
            Self::ReversalMismatch(why) => write!(
                f,
                "the reversal is not the exact mirror of its original: {why}"
            ),
            Self::AlreadyReversed { entry } => {
                write!(f, "entry {entry} already has its one reversal")
            }
            Self::UnknownOriginal { entry } => {
                write!(f, "entry {entry}, which this reverses, is not held")
            }
            Self::PartialReversalUnsupported => {
                write!(f, "part of an entry cannot be reversed; reverse the whole entry and post a new one")
            }
            Self::UnsupportedVersion(version) => {
                write!(f, "format {version} is not one this ledger knows")
            }
            Self::DuplicateKey { key } => write!(f, "{key} is given twice"),
            Self::BudgetExhausted => {
                write!(f, "the work allowed ran out before the check finished")
            }
            Self::ChainBroken { sequence, why } => {
                write!(f, "the history breaks at {sequence}: {why}")
            }
            Self::BalanceDiscrepancy { account, currency } => {
                write!(
                    f,
                    "the kept balance of {account} in {currency} is not what its entries sum to"
                )
            }
            Self::CoverageMismatch => {
                write!(f, "the figures agree but the entries behind them differ")
            }
            Self::SignatureNotOverThisCheckpoint => write!(
                f,
                "the signature offered was checked over other bytes, so it says nothing about this checkpoint"
            ),
            Self::IncomparableCut => {
                write!(f, "these entries do not start where the kept balance ended")
            }
        }
    }
}

impl std::error::Error for LedgerError {}
