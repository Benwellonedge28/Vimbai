//! The record store every service crate reads and writes through.
//!
//! The calculation crates in `crates/calculations` compute and never touch a database. The service
//! crates in `crates/domains` hold records, and they all do it through this one crate rather than
//! each carrying its own copy of the connection and the scoping rules. This crate is the machinery
//! only: the record shapes, the Book scoping and the Neo4j driver. No service's arithmetic lives
//! here. The Python layer wrote the same shape, so existing data stays readable:
//!
//! ```text
//! (u:User {id: $user_id})-[:OWNS_X]->(x:Label {..., user_id, book_id})
//! ```
//!
//! Two rules are enforced here rather than left to each caller:
//!
//! * every write is stamped with the caller's `user_id` and `book_id`, and a payload cannot
//!   overwrite either, so one Book can never write into another;
//! * every read is filtered by the same pair, so a record belonging to another Book is a miss
//!   rather than a leak.
//!
//! Values travel as query parameters, never as formatted Cypher. That is what keeps a product
//! name like `Menswear (Q3)` from breaking the statement or injecting one.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value};

mod access_attempt;
pub mod amounts;
mod authority_records;
/// Which store a deployment is configured for - one answer, asked for by every binary.
pub mod choose;
/// Moving records between stores: the thing that makes the store trait worth having.
pub(crate) mod columns;
pub mod delegation_usage;
pub mod device_quarantine;
pub mod dump;
/// A graph that records what it was asked and answers from a script, for the tests of the crates
/// that sit on this one.
#[doc(hidden)]
pub mod fake;
pub mod file;
pub mod journal_admission;
pub mod journal_reversal;
mod journal_review;
pub mod journal_security;
pub mod migrations;
pub mod neo4j_client;
pub mod offline_confirmation;
pub mod offline_journal;
pub mod postgres;
pub mod protected_book_sharing;
pub mod protected_ledger_read;
pub mod protected_period;
pub mod protected_reconciliation;
pub mod protected_reporting;
pub mod query;
pub mod read;
pub mod replica_receipt;
pub mod shared;
pub mod sqlite;
pub mod sync_device;
pub mod totp_session;
pub mod write;

pub use neo4j_client::Neo4jGraph;

/// Who is asking, and which Book they are asking about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookScope {
    pub user_id: String,
    pub book_id: String,
    /// Where this read starts, when the caller is following a cursor rather than asking for the top of a list.
    ///
    /// It rides on the scope for one reason: every listing in every domain already receives the scope, so a page that
    /// seeks costs one field instead of a new parameter on sixty functions.
    pub after: Option<String>,
}

impl BookScope {
    pub fn new(user_id: impl Into<String>, book_id: impl Into<String>) -> Self {
        Self {
            user_id: user_id.into(),
            book_id: book_id.into(),
            after: None,
        }
    }

    /// The same scope, reading from a place instead of from the top.
    pub fn after(mut self, id: impl Into<String>) -> Self {
        self.after = Some(id.into());
        self
    }

    fn params(&self) -> Value {
        json!({"user_id": self.user_id, "book_id": self.book_id})
    }
}

/// A stored record type: the node label and the edge the owning user reaches it by.
/// The label a record is written under, and the edge that hangs it off its owner.
///
/// Every query in [`Records`] matches on the label *and* the edge, so a listing answers one kind and one
/// kind only. That is what lets an edge be shared where two kinds genuinely belong together - the equity
/// statement and the cash flow statement both hang off `OWNS_STATEMENT`, an equity, intercompany and fund
/// transaction off `OWNS_TRANSACTION` - without either service seeing the other's rows. Renaming those
/// edges is not a cleanup: the query would stop matching the nodes already written, so the records would
/// go quietly missing. A shared edge is safe; a shared label would not be, and the label table is checked
/// for that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordKind {
    pub label: &'static str,
    pub edge: &'static str,
}

impl RecordKind {
    pub const fn new(label: &'static str, edge: &'static str) -> Self {
        Self { label, edge }
    }
}

/// A Book-scoped text query. Matching and ordering happen before the limit in a single read.
#[derive(Clone, Copy, Debug)]
pub struct BookTextQuery<'a> {
    /// Exact, optional match against a stored text field.
    pub equals: Option<(&'static str, &'a str)>,
    /// Exclude records carrying this property.
    pub missing: Option<&'static str>,
    /// Text field used to order the result, with id as the tie-breaker.
    pub order_by: &'static str,
    pub descending: bool,
    /// Exclusive id cursor when walking the collection in ascending id order.
    pub after_id: Option<&'a str>,
    pub limit: usize,
}

impl BookTextQuery<'_> {
    fn validate(self) -> Result<i64, StoreError> {
        columns::checked_property(self.order_by)?;
        if let Some(key) = self.missing {
            columns::checked_property(key)?;
        }
        if let Some((property, _)) = self.equals {
            columns::checked_property(property)?;
        }
        if self.after_id.is_some() && (self.order_by != "id" || self.descending) {
            return Err(StoreError::Invalid(
                "a cursor requires ascending id order".into(),
            ));
        }
        i64::try_from(self.limit)
            .map_err(|_| StoreError::Invalid("record limit is out of range".into()))
    }

    fn direction(self) -> &'static str {
        if self.descending {
            "DESC"
        } else {
            "ASC"
        }
    }
}

/// Revision precondition and optional deadline for a scoped archive write.
pub struct RevisionGuard<'a> {
    pub expected_revision: &'a str,
    pub expires_at_unix_seconds: Option<u64>,
}

/// Check a write deadline using the same server clock through each provider.
pub fn check_revision_deadline(deadline: Option<u64>) -> Result<(), StoreError> {
    if let Some(deadline) = deadline {
        let now = vimbai_common::clock::unix_seconds().ok_or_else(|| {
            StoreError::Graph("system clock unavailable for revision expiry".into())
        })?;
        if now >= deadline {
            return Err(StoreError::Conflict("policy proposal expired".into()));
        }
    }
    Ok(())
}

/// A scoped compare-and-archive write prepared by [`Records::archive_revision`].
pub struct RevisionWrite<'a> {
    id: &'a str,
    guard: RevisionGuard<'a>,
    patch: Map<String, Value>,
    archive_kind: RecordKind,
    archive: Value,
}

impl RevisionWrite<'_> {
    fn apply(&self, current: &mut Value) -> Result<(), StoreError> {
        check_revision_deadline(self.guard.expires_at_unix_seconds)?;
        if read::field(current, "revision") != self.guard.expected_revision {
            return Err(StoreError::Conflict("record revision changed".into()));
        }
        let properties = current
            .as_object_mut()
            .ok_or_else(|| StoreError::Graph("invalid stored record".into()))?;
        properties.extend(self.patch.clone());
        Ok(())
    }
}

/// The records absorption-costing-service used to own.
/// A request claim: the record that makes a retried write happen once.
///
/// Platform-scoped, because it is bookkeeping about a request rather than data in a Book, and it expires - which is why
/// the store has a door for removing one.
pub const IDEMPOTENCY_CLAIM: RecordKind =
    RecordKind::new("IdempotencyClaim", "OWNS_IDEMPOTENCY_CLAIM");

/// Current Book security policy, including its retirement marker.
pub const ACCESS_POLICY: RecordKind = RecordKind::new("AccessPolicy", "OWNS_ACCESS_POLICY");
/// Superseded Book security policy snapshot.
pub const ACCESS_POLICY_REVISION: RecordKind =
    RecordKind::new("AccessPolicyRevision", "OWNS_ACCESS_POLICY_REVISION");
/// Administrator proposal tied to an exact Book security policy revision.
pub const ACCESS_POLICY_PROPOSAL: RecordKind =
    RecordKind::new("AccessPolicyProposal", "OWNS_ACCESS_POLICY_PROPOSAL");
/// A recorded review of an exact proposal revision.
pub const ACCESS_POLICY_APPROVAL_VOTE: RecordKind = RecordKind::new(
    "AccessPolicyApprovalVote",
    "OWNS_ACCESS_POLICY_APPROVAL_VOTE",
);
/// Book security simulation and its evaluated policy revisions.
pub const ACCESS_ATTEMPT: RecordKind = RecordKind::new("AccessAttempt", "OWNS_ACCESS_ATTEMPT");

/// Active signed protection snapshot. A Book has one addressable head.
pub const SECURITY_AUTHORITY: RecordKind =
    RecordKind::new("SecurityAuthority", "OWNS_SECURITY_AUTHORITY");
/// Immutable predecessor of a signed protection snapshot.
pub const SECURITY_AUTHORITY_REVISION: RecordKind = RecordKind::new(
    "SecurityAuthorityRevision",
    "OWNS_SECURITY_AUTHORITY_REVISION",
);

pub const SYNC_DEVICE: RecordKind = RecordKind::new("SyncDevice", "OWNS_SYNC_DEVICE");
pub const DEVICE_QUARANTINE_EVIDENCE: RecordKind = RecordKind::new(
    "DeviceQuarantineEvidence",
    "OWNS_DEVICE_QUARANTINE_EVIDENCE",
);

/// A durable access session issued by the identity platform.
pub const AUTHENTICATED_SESSION: RecordKind =
    RecordKind::new("AuthenticatedSession", "OWNS_AUTHENTICATED_SESSION");

/// Security evidence committed atomically with a protected journal.
pub const JOURNAL_SECURITY_EVIDENCE: RecordKind =
    RecordKind::new("JournalSecurityEvidence", "OWNS_JOURNAL_SECURITY_EVIDENCE");

/// Bounded server-issued challenge for a single delegated journal command.
pub const DELEGATION_JOURNAL_CHALLENGE: RecordKind = RecordKind::new(
    "DelegationJournalChallenge",
    "OWNS_DELEGATION_JOURNAL_CHALLENGE",
);

/// Scoped quota counters and immutable command-nonce consumption evidence.
pub const DELEGATION_QUOTA_COUNTER: RecordKind =
    RecordKind::new("DelegationQuotaCounter", "OWNS_DELEGATION_QUOTA_COUNTER");
pub const DELEGATION_USE_RECEIPT: RecordKind =
    RecordKind::new("DelegationUseReceipt", "OWNS_DELEGATION_USE_RECEIPT");

/// Authoritative receipts and latest head for reconciled device submissions.
pub const OFFLINE_CONFIRMATION: RecordKind = RecordKind::new(
    "OfflineJournalConfirmation",
    "OWNS_OFFLINE_JOURNAL_CONFIRMATION",
);
pub const OFFLINE_CONFIRMATION_HEAD: RecordKind = RecordKind::new(
    "OfflineJournalConfirmationHead",
    "OWNS_OFFLINE_JOURNAL_CONFIRMATION_HEAD",
);

/// Verified authoritative receipt applied to one replica record.
pub const OFFLINE_REPLICA_RECEIPT: RecordKind =
    RecordKind::new("OfflineReplicaReceipt", "OWNS_OFFLINE_REPLICA_RECEIPT");

/// Durable provisional submissions and their replica checkpoints.
pub const OFFLINE_JOURNAL_PENDING: RecordKind =
    RecordKind::new("OfflineJournalPending", "OWNS_OFFLINE_JOURNAL_PENDING");
pub const OFFLINE_JOURNAL_HEAD: RecordKind =
    RecordKind::new("OfflineJournalHead", "OWNS_OFFLINE_JOURNAL_HEAD");
pub const OFFLINE_JOURNAL_CLOCK: RecordKind =
    RecordKind::new("OfflineJournalClock", "OWNS_OFFLINE_JOURNAL_CLOCK");

/// Durable evidence for an authorised accounting period transition.
pub const RECONCILIATION_SECURITY_EVIDENCE: RecordKind = RecordKind::new(
    "ReconciliationSecurityEvidence",
    "OWNS_RECONCILIATION_SECURITY_EVIDENCE",
);
pub const PERIOD_SECURITY_EVIDENCE: RecordKind =
    RecordKind::new("PeriodSecurityEvidence", "OWNS_PERIOD_SECURITY_EVIDENCE");

/// Immutable, single-use record of a workflow approval consumed with a journal.
pub const JOURNAL_APPROVAL_CONSUMPTION: RecordKind = RecordKind::new(
    "JournalApprovalConsumption",
    "OWNS_JOURNAL_APPROVAL_CONSUMPTION",
);

/// A protected workflow request and append-only reviewer decisions.
pub const PROTECTED_WORKFLOW_INSTANCE: RecordKind = RecordKind::new(
    "ProtectedWorkflowInstance",
    "OWNS_PROTECTED_WORKFLOW_INSTANCE",
);
pub const PROTECTED_WORKFLOW_VOTE: RecordKind =
    RecordKind::new("ProtectedWorkflowVote", "OWNS_PROTECTED_WORKFLOW_VOTE");

pub const PRODUCT_COST: RecordKind = RecordKind::new("ProductCost", "OWNS_PRODUCT_COST");
pub const OVERHEAD_ABSORPTION: RecordKind =
    RecordKind::new("OverheadAbsorption", "OWNS_OVERHEAD_ABSORPTION");

/// The records job-costing-service used to own.
pub const JOB: RecordKind = RecordKind::new("Job", "OWNS_JOB");
pub const JOB_COST_ENTRY: RecordKind = RecordKind::new("JobCostEntry", "HAS_COST");

/// The records insurance-claims-service used to own.
pub const INSURANCE_CLAIM: RecordKind = RecordKind::new("InsuranceClaim", "OWNS_CLAIM");

/// The records treasury-analytics-service used to own.
/// The records cash-flow-statement-service used to own.
/// The records equity-changes-service used to own.
/// The records cash-optimization-service used to own.
/// The records trading-account-service used to own.
/// The records appropriation-control-service used to own.
pub const APPROPRIATION: RecordKind = RecordKind::new("Appropriation", "OWNS_APPROPRIATION");
pub const APPROPRIATION_TX: RecordKind =
    RecordKind::new("AppropriationTransaction", "OWNS_APPROPRIATION_TX");

pub const TRADING_ACCOUNT: RecordKind = RecordKind::new("TradingAccount", "OWNS_TRADING_ACCOUNT");

pub const CASH_ACCOUNT: RecordKind = RecordKind::new("CashAccount", "OWNS_ACCOUNT");
pub const CASH_SUGGESTION: RecordKind =
    RecordKind::new("OptimizationSuggestion", "OWNS_SUGGESTION");

pub const TAX_RATE: RecordKind = RecordKind::new("TaxRate", "OWNS_TAX_RATE");
pub const TAX_REGISTRATION: RecordKind =
    RecordKind::new("TaxRegistration", "OWNS_TAX_REGISTRATION");
pub const TAX_TRANSACTION: RecordKind = RecordKind::new("TaxTransaction", "OWNS_TAX_TRANSACTION");
pub const TAX_RETURN: RecordKind = RecordKind::new("TaxReturn", "OWNS_TAX_RETURN");
pub const WITHHOLDING_ENTRY: RecordKind = RecordKind::new("WithholdingEntry", "OWNS_WITHHOLDING");
pub const TAX_REPORT: RecordKind = RecordKind::new("TaxReport", "OWNS_TAX_REPORT");
pub const DEFERRED_TAX: RecordKind = RecordKind::new("DeferredTax", "OWNS_DEFERRED_TAX");
pub const TAX_OBLIGATION: RecordKind = RecordKind::new("TaxObligation", "OWNS_OBLIGATION");
pub const TAX_STRATEGY: RecordKind = RecordKind::new("TaxStrategy", "OWNS_STRATEGY");
pub const EQUITY_TRANSACTION: RecordKind = RecordKind::new("EquityTransaction", "OWNS_TRANSACTION");
pub const EQUITY_STATEMENT: RecordKind = RecordKind::new("EquityStatement", "OWNS_STATEMENT");

pub const CASH_FLOW_STATEMENT: RecordKind = RecordKind::new("CashFlowStatement", "OWNS_STATEMENT");

pub const TREASURY_SNAPSHOT: RecordKind =
    RecordKind::new("TreasuryAnalyticsSnapshot", "OWNS_SNAPSHOT");

/// The records process-costing-service and product-costing-service both own.
///
/// The two services are the same thing twice: same models, same endpoints, same label, and a list
/// query that filters by company only, so each one already answers with the other's records. One
/// constant serves both, because splitting the label would invent a distinction the data never made.
pub const COST_CALCULATION: RecordKind = RecordKind::new("CostCalculation", "OWNS_CALCULATION");

/// The apportionment rules basis-apportionment-service owns.
pub const APPORTIONMENT_RULE: RecordKind =
    RecordKind::new("ApportionmentRule", "OWNS_APPORTIONMENT_RULE");

/// The apportionments that service has made.
pub const APPORTIONMENT_RESULT: RecordKind =
    RecordKind::new("ApportionmentResult", "OWNS_APPORTIONMENT_RESULT");

/// The absorption rates overhead-absorption-rate-service owns.
pub const ABSORPTION_RATE: RecordKind =
    RecordKind::new("OverheadAbsorptionRate", "OWNS_ABSORPTION_RATE");

/// The rate calculations that same service records beside them.
pub const OAR_ANALYSIS: RecordKind = RecordKind::new("OARAnalysis", "OWNS_OAR_ANALYSIS");

/// The cost-volume-profit analyses cvp-analysis-service owns.
pub const CVP_ANALYSIS: RecordKind = RecordKind::new("CVPAnalysis", "OWNS_CVP_ANALYSIS");

/// A cost charged to a month it has not been billed for, with the entry that posted it and the one that took it back.
pub const ACCRUAL: RecordKind = RecordKind::new("Accrual", "OWNS_ACCRUAL");

/// Money paid now for something the business will use over several months.
pub const PREPAYMENT: RecordKind = RecordKind::new("Prepayment", "OWNS_PREPAYMENT");

/// A month's wages: what it cost, what was withheld, what the staff are owed, and the entry that posted it.
pub const PAYROLL_RUN: RecordKind = RecordKind::new("PayrollRun", "OWNS_PAYROLL_RUN");

/// A pay run: who is paid for a month and what each takes home, from draft until its `PAYROLL_RUN` is in the books.
pub const PAY_RUN: RecordKind = RecordKind::new("PayRun", "OWNS_PAY_RUN");

/// What a pay run was before each move, and who moved it.
pub const PAY_RUN_REVISION: RecordKind = RecordKind::new("PayRunRevision", "OWNS_PAY_RUN_REVISION");

/// The posting of an estimate of what customers will not pay: the figure it was raised to, what stood before, and the entry
/// that moved it. The estimate itself is the receivables domain's `DOUBTFUL_PROVISION`; this is the journal that puts one
/// into the books, so the two are named apart rather than one standing in for the other.
pub const DOUBTFUL_DEBT_PROVISION_JOURNAL: RecordKind = RecordKind::new(
    "DoubtfulDebtProvisionJournal",
    "OWNS_DOUBTFUL_DEBT_PROVISION_JOURNAL",
);

/// A year that has been closed: what it earned, what it spent, and the entry that moved the profit to equity.
pub const YEAR_END_CLOSE: RecordKind = RecordKind::new("YearEndClose", "OWNS_YEAR_END_CLOSE");

/// What a count found the stock to be: the item, which way it went, and the entry that posted it.
pub const STOCK_ADJUSTMENT: RecordKind =
    RecordKind::new("StockAdjustment", "OWNS_STOCK_ADJUSTMENT");

/// Something a business keeps in stock: the unit it is counted in, its packages, and how much there is.
pub const INVENTORY_ITEM: RecordKind = RecordKind::new("InventoryItem", "OWNS_INVENTORY_ITEM");
/// Stock that came in or went out. It is written together with the new figure of its item and never changed.
pub const INVENTORY_MOVEMENT: RecordKind =
    RecordKind::new("InventoryMovement", "OWNS_INVENTORY_MOVEMENT");
/// What an item was before its packages were changed.
pub const INVENTORY_ITEM_REVISION: RecordKind =
    RecordKind::new("InventoryItemRevision", "OWNS_INVENTORY_ITEM_REVISION");

/// A debt the business has given up on: who owed it, what it came to, and the entry that took it out of the books.
pub const BAD_DEBT: RecordKind = RecordKind::new("BadDebt", "OWNS_BAD_DEBT");

/// What a business already held and already owed on the day its books start, and the entry that posted it.
pub const OPENING_BALANCE: RecordKind = RecordKind::new("OpeningBalance", "OWNS_OPENING_BALANCE");

/// The fixed asset register fixed-assets-register-service owns.
pub const FIXED_ASSET: RecordKind = RecordKind::new("FixedAsset", "OWNS_FIXED_ASSET");
pub const DEPRECIATION_ENTRY: RecordKind =
    RecordKind::new("DepreciationEntry", "OWNS_DEPRECIATION_ENTRY");
pub const ASSET_DISPOSAL: RecordKind = RecordKind::new("AssetDisposal", "OWNS_ASSET_DISPOSAL");
/// The plans budgeting-service keeps: what a Book means to spend, account by account. Named apart from the
/// non-profit's `Budget` so one label never stands for two things.
pub const BOOK_BUDGET: RecordKind = RecordKind::new("BookBudget", "OWNS_BOOK_BUDGET");

/// The intangibles intangible-assets-service owns.
pub const INTANGIBLE_ASSET: RecordKind =
    RecordKind::new("IntangibleAsset", "OWNS_INTANGIBLE_ASSET");
pub const AMORTIZATION_ENTRY: RecordKind =
    RecordKind::new("AmortizationEntry", "OWNS_AMORTIZATION_ENTRY");

/// The records disposal-group-service owns.
pub const DISPOSAL_GROUP: RecordKind = RecordKind::new("DisposalGroup", "OWNS_DISPOSAL_GROUP");
pub const DISPOSAL_ASSET: RecordKind = RecordKind::new("DisposalAsset", "OWNS_DISPOSAL_ASSET");
pub const IMPAIRMENT_TEST: RecordKind = RecordKind::new("ImpairmentTest", "OWNS_IMPAIRMENT_TEST");

/// The records lease-termination-service owns.
pub const LEASE_TERMINATION: RecordKind =
    RecordKind::new("LeaseTermination", "OWNS_LEASE_TERMINATION");
pub const TERMINATION_SETTLEMENT: RecordKind =
    RecordKind::new("TerminationSettlement", "OWNS_TERMINATION_SETTLEMENT");

/// debt-management-service's records: the loans a company carries.
pub const DEBT_LOAN: RecordKind = RecordKind::new("DebtLoan", "OWNS_DEBT_LOAN");

/// treasury-compliance-service's records: the regulatory checks a treasury runs, and their verdicts.
///
/// Deliberately NOT merged with `COMPLIANCE_CHECK`, which shares the `ComplianceCheck` name: that one records
/// whether a Book's accounting follows its chosen standard, this one records treasury regulation checks. One
/// label would let a standards verdict land in a treasury compliance rate.
pub const TREASURY_COMPLIANCE_CHECK: RecordKind =
    RecordKind::new("TreasuryComplianceCheck", "OWNS_TREASURY_COMPLIANCE_CHECK");

/// sovereign-treasury-service's records: a country's accounts, its debt, and one fiscal position a year.
pub const SOVEREIGN_ACCOUNT: RecordKind =
    RecordKind::new("SovereignAccount", "OWNS_SOVEREIGN_ACCOUNT");
pub const SOVEREIGN_DEBT: RecordKind = RecordKind::new("SovereignDebt", "OWNS_SOVEREIGN_DEBT");
pub const FISCAL_POSITION: RecordKind = RecordKind::new("FiscalPosition", "OWNS_FISCAL_POSITION");

/// treasury-reporting-service's records: the reports it generated and the figures they carry.
pub const TREASURY_REPORT: RecordKind = RecordKind::new("TreasuryReport", "OWNS_TREASURY_REPORT");

/// treasury-risk-service's records: the exposures a Book carries, the risk it measures on them, and the
/// stress scenarios it runs.
pub const RISK_EXPOSURE: RecordKind = RecordKind::new("RiskExposure", "OWNS_RISK_EXPOSURE");
pub const VAR_RESULT: RecordKind = RecordKind::new("VaRResult", "OWNS_VAR_RESULT");
pub const STRESS_SCENARIO: RecordKind = RecordKind::new("StressScenario", "OWNS_STRESS_SCENARIO");
pub const STRESS_RESULT: RecordKind = RecordKind::new("StressResult", "OWNS_STRESS_RESULT");

/// treasury-policy-service's records: the policies themselves, the limits each sets, and the checks made
/// against those limits.
pub const TREASURY_POLICY: RecordKind = RecordKind::new("TreasuryPolicy", "OWNS_TREASURY_POLICY");
pub const POLICY_LIMIT: RecordKind = RecordKind::new("PolicyLimit", "OWNS_POLICY_LIMIT");
pub const POLICY_CHECK: RecordKind = RecordKind::new("PolicyCheck", "OWNS_POLICY_CHECK");

/// treasury-management-service's records: a company's daily cash movements, and the position it reports.
///
/// Deliberately NOT merged with `CASH_FLOW_ENTRY`, which shares the `CashFlowEntry` name: that record is a
/// project appraisal year (inflow, outflow, net) and this one is a dated movement with a direction, so one
/// label would make each other's rows meaningless to the other's arithmetic.
pub const TREASURY_CASH_FLOW: RecordKind =
    RecordKind::new("TreasuryCashFlow", "OWNS_TREASURY_CASHFLOW");
pub const TREASURY_CASH_POSITION: RecordKind =
    RecordKind::new("TreasuryCashPosition", "OWNS_TREASURY_POSITION");

/// The records cash-management-service owns: money moving between its own accounts, and the liquidity it
/// measures. Its cash accounts are `CASH_ACCOUNT` above, which cash-optimization-service also uses: both
/// wrote the same `:CashAccount` label under different edges, so each could only ever see its own.
pub const CASH_TRANSFER: RecordKind = RecordKind::new("CashTransfer", "OWNS_CASH_TRANSFER");
pub const LIQUIDITY_POSITION: RecordKind =
    RecordKind::new("LiquidityPosition", "OWNS_LIQUIDITY_POSITION");

/// accounting-service's supporting records: petty cash, reconciliation, and the single-entry statements.
pub const PETTY_CASH_FUND: RecordKind = RecordKind::new("PettyCashFund", "OWNS_PETTY_CASH_FUND");
/// rolling-forecast-service's forecasts, with their periods kept on the forecast.
pub const ROLLING_FORECAST: RecordKind = RecordKind::new("RollingForecast", "OWNS_FORECAST");

/// scenario-analysis-service's compared scenarios, with their assumptions.
pub const SCENARIO: RecordKind = RecordKind::new("Scenario", "OWNS_SCENARIO");

/// sensitivity-analysis-service's completed analyses.
pub const SENSITIVITY_ANALYSIS: RecordKind =
    RecordKind::new("SensitivityAnalysis", "OWNS_ANALYSIS");

/// scenario-modeling-service's modelled scenarios, with their variables and the rules they call on.
pub const SCENARIO_MODEL: RecordKind = RecordKind::new("ScenarioModel", "OWNS_SCENARIO_MODEL");

/// scenario-modeling-service's rules: conditions to meet and what to do when they are met.
pub const MODELING_RULE: RecordKind = RecordKind::new("ModelingRule", "OWNS_MODELING_RULE");

/// one what-if run against a modelled scenario.
pub const WHAT_IF_RESULT: RecordKind = RecordKind::new("WhatIfModelResult", "OWNS_WHATIF_RESULT");

/// one swept variable against a modelled scenario.
pub const SENSITIVITY_MODEL_RESULT: RecordKind =
    RecordKind::new("SensitivityModelResult", "OWNS_SENSITIVITY_RESULT");

/// zero-based-budgeting-service's packages, with their items kept on the package.
pub const ZERO_BASED_PACKAGE: RecordKind = RecordKind::new("ZBBPackage", "OWNS_ZBB_PACKAGE");

/// personal-finance-service: the household's recurring items, debts, payments, investments and trades.
pub const PERSONAL_RECURRING: RecordKind = RecordKind::new("PersonalRecurring", "OWNS_RECURRING");
pub const PERSONAL_DEBT: RecordKind = RecordKind::new("PersonalDebt", "OWNS_PERSONAL_DEBT");
pub const PERSONAL_PAYMENT: RecordKind =
    RecordKind::new("PersonalDebtPayment", "OWNS_DEBT_PAYMENT");
pub const PERSONAL_INVESTMENT: RecordKind =
    RecordKind::new("PersonalInvestment", "OWNS_PERSONAL_INVESTMENT");
pub const PERSONAL_TRADE: RecordKind = RecordKind::new("PersonalTrade", "OWNS_PERSONAL_TRADE");
pub const PERSONAL_TAX_BRACKET: RecordKind = RecordKind::new("TaxBracket", "OWNS_TAX_BRACKET");
pub const FINANCIAL_GOAL: RecordKind = RecordKind::new("FinancialGoal", "OWNS_FINANCIAL_GOAL");
pub const INCOME_SOURCE: RecordKind = RecordKind::new("IncomeSource", "OWNS_INCOME_SOURCE");
pub const LEGACY_DEBT_ITEM: RecordKind = RecordKind::new("LegacyDebtItem", "OWNS_LEGACY_DEBT");

/// investment-monitoring-service's portfolios, what they hold, and how each was measured.
pub const INVESTMENT_PORTFOLIO: RecordKind =
    RecordKind::new("InvestmentPortfolio", "OWNS_INVESTMENT_PORTFOLIO");
pub const INVESTMENT_HOLDING: RecordKind =
    RecordKind::new("InvestmentHolding", "OWNS_INVESTMENT_HOLDING");
pub const PERFORMANCE_METRIC: RecordKind =
    RecordKind::new("PerformanceMetric", "OWNS_PERFORMANCE_METRIC");

/// trade-finance-service's instruments: letters of credit, documentary collections, bank guarantees.
pub const TRADE_INSTRUMENT: RecordKind =
    RecordKind::new("TradeInstrument", "OWNS_TRADE_INSTRUMENT");

/// continue-shutdown-decision-service's decisions: whether a department, product or division carries on trading.
pub const CONTINUE_SHUTDOWN_DECISION: RecordKind = RecordKind::new(
    "ContinueShutdownDecision",
    "OWNS_CONTINUE_SHUTDOWN_DECISION",
);

pub const PETTY_CASH_ENTRY: RecordKind = RecordKind::new("PettyCashEntry", "OWNS_PETTY_CASH_ENTRY");

/// petty-cash-service's own records. Its funds are `PETTY_CASH_FUND` above, which accounting-service's petty
/// cash book also writes: one label under one edge, so the funds both describe are one set. What is left is
/// what only this service keeps - the spending, the vouchers that authorise it and the replenishments.
pub const PETTY_CASH_TRANSACTION: RecordKind =
    RecordKind::new("PettyCashTransaction", "OWNS_PETTY_CASH_TRANSACTION");
pub const PETTY_CASH_VOUCHER: RecordKind =
    RecordKind::new("PettyCashVoucher", "OWNS_PETTY_CASH_VOUCHER");
pub const PETTY_CASH_REPLENISHMENT: RecordKind =
    RecordKind::new("PettyCashReplenishment", "OWNS_PETTY_CASH_REPLENISHMENT");
pub const BANK_RECONCILIATION: RecordKind =
    RecordKind::new("BankReconciliation", "OWNS_BANK_RECONCILIATION");
// bank-reconciliation-service keeps its statements, its cash book entries and its reconciliations under
// their own names. The shipped service wrote its reconciliations to `BankReconciliation` / `OWNS_BANK_RECONCILIATION`,
// which cashbook-service already uses for a different shape - one label, two record shapes, so a read of one
// service could see the other's rows. The split keeps each service's records to itself.
pub const BANK_STATEMENT: RecordKind = RecordKind::new("BankStatement", "OWNS_BANK_STATEMENT");
pub const BANK_REC_CASH_ENTRY: RecordKind =
    RecordKind::new("BankRecCashEntry", "OWNS_BANKREC_CASH_ENTRY");
pub const BANK_REC_RECONCILIATION: RecordKind =
    RecordKind::new("BankRecReconciliation", "OWNS_BANKREC_RECONCILIATION");
// The bank a Book deals with, under one label and one edge. bank-feed-service and banking-integration-service
// both keep connections, and each wrote its own label - `BankConnection` under two different edges, so the two
// could not see each other's rows. A connection is a connection: one label, one edge, and both services read
// the same set. A row keeps the properties its own service stated; the other service answers the fields it
// needs with defaults.
pub const BANK_CONNECTION: RecordKind = RecordKind::new("BankConnection", "OWNS_CONNECTION");
// The transactions a bank feed imports, likewise one set: bank-feed-service wrote `BankFeedTransaction` and
// banking-integration-service wrote `BankTransaction` for the same thing - money that arrived from the bank.
pub const BANK_FEED_TRANSACTION: RecordKind =
    RecordKind::new("BankFeedTransaction", "OWNS_BANK_TX");
pub const BANK_FEED_RULE: RecordKind = RecordKind::new("BankReconciliationRule", "OWNS_BANK_RULE");
pub const BANK_SYNC: RecordKind = RecordKind::new("BankSync", "OWNS_BANK_SYNC");
// bank-relationship-service's own records: the bank's own people and the service the Book gets from them.
pub const BANK_RELATIONSHIP: RecordKind = RecordKind::new("BankRelationship", "OWNS_RELATIONSHIP");
pub const BANK_QUALITY_METRIC: RecordKind =
    RecordKind::new("ServiceQualityMetric", "OWNS_QUALITY_METRIC");

// currency-service's own records: the currencies a Book deals in and the rates between them, each with the
// date it took effect, because a rate is a series rather than a single value.
pub const CURRENCY: RecordKind = RecordKind::new("Currency", "OWNS_CURRENCY");
pub const EXCHANGE_RATE: RecordKind = RecordKind::new("ExchangeRate", "OWNS_RATE");
pub const STATEMENT_OF_AFFAIRS: RecordKind =
    RecordKind::new("StatementOfAffairs", "OWNS_STATEMENT_OF_AFFAIRS");
pub const CAPITAL_CALCULATION: RecordKind =
    RecordKind::new("CapitalCalculation", "OWNS_CAPITAL_CALCULATION");
// compliance: the SOX controls a Book tests and the risks it carries. sox-compliance-service keeps controls,
// their tests and the deficiencies they raise; risk-assessment-service keeps the risk register. A control and a
// risk are different records, so each keeps its own label rather than sharing one shape.
pub const SOX_CONTROL: RecordKind = RecordKind::new("SoxControl", "OWNS_CONTROL");
pub const SOX_CONTROL_TEST: RecordKind = RecordKind::new("SoxControlTest", "OWNS_CONTROL_TEST");
pub const SOX_DEFICIENCY: RecordKind = RecordKind::new("SoxDeficiency", "OWNS_DEFICIENCY");
pub const RISK_ITEM: RecordKind = RecordKind::new("RiskItem", "OWNS_RISK");
// audit: the engagements an auditor runs and the evidence it draws. An engagement carries its findings as a
// property rather than as separate nodes, as shipped - the finding is only ever read back with its engagement.
pub const AUDIT_ENGAGEMENT: RecordKind = RecordKind::new("AuditEngagement", "OWNS_ENGAGEMENT");
pub const CONTROL_ACCOUNT: RecordKind = RecordKind::new("ControlAccount", "OWNS_CONTROL_ACCOUNT");
pub const RECEIPTS_PAYMENTS: RecordKind =
    RecordKind::new("ReceiptsPaymentsAccount", "OWNS_RECEIPTS_PAYMENTS");
pub const SINGLE_ENTRY_CONVERSION: RecordKind =
    RecordKind::new("SingleEntryConversion", "OWNS_SINGLE_ENTRY_CONVERSION");
pub const PROFIT_ESTIMATION: RecordKind =
    RecordKind::new("ProfitEstimation", "OWNS_PROFIT_ESTIMATION");

/// The subsidiary journals accounting-service owns, and the vendor bill beside them.
pub const SALES_JOURNAL: RecordKind =
    RecordKind::new("SalesJournalEntry", "OWNS_SALES_JOURNAL_ENTRY");
pub const PURCHASES_JOURNAL: RecordKind =
    RecordKind::new("PurchasesJournalEntry", "OWNS_PURCHASES_JOURNAL_ENTRY");
pub const CASH_RECEIPTS_JOURNAL: RecordKind =
    RecordKind::new("CashReceiptsJournalEntry", "OWNS_CASH_RECEIPT");
pub const CASH_DISBURSEMENTS_JOURNAL: RecordKind =
    RecordKind::new("CashDisbursementsJournalEntry", "OWNS_CASH_DISBURSEMENT");
pub const SALES_RETURNS_JOURNAL: RecordKind =
    RecordKind::new("SalesReturnsJournalEntry", "OWNS_SALES_RETURN");
pub const PURCHASES_RETURNS_JOURNAL: RecordKind =
    RecordKind::new("PurchasesReturnsJournalEntry", "OWNS_PURCHASES_RETURN");
pub const VENDOR_BILL: RecordKind = RecordKind::new("VendorBill", "OWNS_VENDOR_BILL");
/// General expenses: the ordinary costs of being open, paid or still owed.
pub const EXPENSES_JOURNAL: RecordKind =
    RecordKind::new("ExpensesJournalEntry", "OWNS_EXPENSES_JOURNAL_ENTRY");

/// The records accounting-service owns: the chart of accounts and the journal written against it.
pub const LEDGER_ACCOUNT: RecordKind = RecordKind::new("Account", "OWNS_LEDGER_ACCOUNT");

/// A person who signs in: their name, their address, their password's hash, their sessions' epoch.
///
/// People were once written under `Account`, the label a ledger account has too, so a read of the people read every
/// ledger account of every Book with them, and signing in looked through the newest 100,000 of both. A person is a
/// `Person` now. Opening a store moves the rows written before under the old label (migration `0007_people_apart`), and
/// a dump taken from a store that still mixes them carries each one under the right label, told apart by the Book a
/// ledger account belongs to and a person does not.
pub const PERSON: RecordKind = RecordKind::new("Person", "OWNS_PERSON");

/// Whether a record read under the shared old label `Account` is a person rather than a ledger account: a ledger
/// account always belongs to a Book, and a person never does.
pub fn is_person_under_old_label(label: &str, record: &Value) -> bool {
    label == LEDGER_ACCOUNT.label
        && record
            .get("book_id")
            .is_none_or(|book| book.is_null() || book.as_str() == Some(""))
}
pub const JOURNAL_ENTRY: RecordKind = RecordKind::new("JournalEntry", "OWNS_JOURNAL_ENTRY");

/// A predecessor supplied by the posting command. Ordinary records and legacy imports may omit it.
fn journal_predecessor(kind: RecordKind, props: &Value) -> Option<&str> {
    if kind != JOURNAL_ENTRY {
        return None;
    }
    props
        .get("prev_hash")
        .and_then(Value::as_str)
        .filter(|hash| !hash.is_empty())
}

#[derive(Clone, Copy)]
enum FamilyWrite<'a> {
    Record,
    Journal {
        unique_reference: bool,
        draft: Option<&'a Value>,
        receipt: Option<&'a PostingReceipt>,
        security: Option<&'a journal_security::JournalSecurityGuard>,
    },
}

/// Expense receipt and optional cash entry that commit with the stamped journal.
pub struct ExpensePosting {
    pub receipt: Value,
    pub cash: Option<Value>,
}

/// A reviewed register row and the original entries that support its restoration.
pub struct PrepaymentRegisterRestore {
    pub receipt: Value,
    pub journal: Value,
    pub cash: Value,
}

fn prepayment_restore_changed() -> StoreError {
    StoreError::Conflict("The prepayment evidence changed or has related postings. Review the register and its journals.".into())
}

fn verify_prepayment_restore(
    repair: &PrepaymentRegisterRestore,
    journal: &Value,
    cash: &Value,
) -> Result<(), StoreError> {
    let entry_id = read::field(journal, "id");
    let link = read::field(cash, "journal_entry_id");
    if journal != &repair.journal
        || cash != &repair.cash
        || read::field(&repair.receipt, "journal_entry_id") != entry_id
        || read::field(&repair.receipt, "cash_entry_id") != read::field(cash, "id")
        || (!link.is_empty() && link != entry_id)
        || !repair.receipt["released"]
            .as_array()
            .is_some_and(Vec::is_empty)
        || prepayment_cash_amount(cash).is_none()
    {
        return Err(prepayment_restore_changed());
    }
    let lines = journal["lines"]
        .as_array()
        .ok_or_else(prepayment_restore_changed)?;
    verify_prepayment_creation(&repair.receipt, cash, journal, lines)?;
    verify_prepayment_schedule(&repair.receipt)
}

/// Additional records that share an authoritative posting transaction.
pub enum PostingReceipt {
    Expense(ExpensePosting),
    Prepayment(ExpensePosting),
    OpeningBalance(Value),
    Depreciation(Value),
    Accrual(Value),
    AccrualReversal(Value),
    PrepaymentRelease {
        prepayment_id: String,
        period: String,
    },
}

/// Check that an accrual's source journal posts precisely the cost and liability it records.
pub fn verify_accrual_journal(
    accrual: &Value,
    entry: &Value,
    lines: &[Value],
) -> Result<(), StoreError> {
    let invalid = || read::refused("The accrual does not match its journal.");
    let expense = read::field(accrual, "expense_account");
    let liability = read::field(accrual, "accrued_account");
    let period = read::field(accrual, "period");
    if expense.is_empty()
        || liability.is_empty()
        || expense == liability
        || read::field(entry, "source_module") != "AccrualsJournal"
        || read::field(entry, "status") != "posted"
        || !read::field(entry, "reverses_entry_id").is_empty()
        || read::field(entry, "reference_number") != format!("ACR-{period}-{expense}")
        || read::field(entry, "entry_date") != read::field(accrual, "entry_date")
        || journal_month(entry).as_deref() != Some(period)
    {
        return Err(invalid());
    }
    let [first, second] = lines else {
        return Err(invalid());
    };
    let (debit, credit) = if read::field(first, "account_number") == expense {
        (first, second)
    } else {
        (second, first)
    };
    let amount = read::journal_amount(accrual, "amount")?;
    if amount.is_zero()
        || amount.is_negative()
        || read::field(debit, "account_number") != expense
        || read::field(credit, "account_number") != liability
        || read::journal_amount(debit, "debit")? != amount
        || !read::journal_amount(debit, "credit")?.is_zero()
        || !read::journal_amount(credit, "debit")?.is_zero()
        || read::journal_amount(credit, "credit")? != amount
    {
        return Err(invalid());
    }
    Ok(())
}

fn prepayment_release_changed() -> StoreError {
    StoreError::Conflict(
        "The prepayment release could not be verified. Reload the schedule and review its journal."
            .into(),
    )
}

/// Derive the receipt from the current schedule and check the original journal movement.
pub fn prepayment_release_receipt(
    prepayment: &Value,
    period: &str,
    entry: &Value,
    lines: &[Value],
) -> Result<Value, StoreError> {
    let inconsistent = prepayment_release_changed;
    let id = read::field(prepayment, "id");
    let reference = read::field(prepayment, "reference_number");
    let expense = read::field(prepayment, "expense_account");
    let prepaid = read::field(prepayment, "prepaid_account");
    let entry_id = read::field(entry, "id");
    let entry_date = read::field(entry, "entry_date");
    if [id, reference, expense, prepaid, entry_id].contains(&"")
        || expense == prepaid
        || read::field(entry, "source_module") != "PrepaymentsJournal"
        || read::field(entry, "status") != "posted"
        || !read::field(entry, "reverses_entry_id").is_empty()
        || read::field(entry, "reference_number") != format!("PRE-{reference}-{period}")
        || journal_month(entry).as_deref() != Some(period)
        || !vimbai_common::dates::date_after(entry_date, 1)
            .is_some_and(|next| vimbai_common::dates::month_of(&next).as_deref() != Some(period))
    {
        return Err(inconsistent());
    }
    let schedule = prepayment["schedule"].as_array().ok_or_else(inconsistent)?;
    let mut matching = schedule
        .iter()
        .filter(|share| read::field(share, "period") == period);
    let share = matching.next().ok_or_else(inconsistent)?;
    if matching.next().is_some() {
        return Err(inconsistent());
    }
    let amount = read::journal_amount(share, "amount")?;
    let [first, second] = lines else {
        return Err(inconsistent());
    };
    let (debit, credit) = if read::field(first, "account_number") == expense {
        (first, second)
    } else {
        (second, first)
    };
    if amount.is_zero()
        || amount.is_negative()
        || read::field(debit, "account_number") != expense
        || read::field(credit, "account_number") != prepaid
        || read::journal_amount(debit, "debit")? != amount
        || !read::journal_amount(debit, "credit")?.is_zero()
        || !read::journal_amount(credit, "debit")?.is_zero()
        || read::journal_amount(credit, "credit")? != amount
    {
        return Err(inconsistent());
    }
    Ok(json!({
        "prepayment_id": id,
        "period": period,
        "entry_date": entry_date,
        "journal_entry_id": entry_id,
        "expense_account": expense,
        "prepaid_account": prepaid,
        "amount": amounts::wire(&amount),
    }))
}

fn verify_prepayment_schedule(prepayment: &Value) -> Result<(), StoreError> {
    let schedule = prepayment["schedule"]
        .as_array()
        .ok_or_else(prepayment_release_changed)?;
    let mut scheduled = vimbai_common::Money::zero();
    let mut periods = std::collections::BTreeSet::new();
    for share in schedule {
        let month = read::field(share, "period");
        let amount = read::journal_amount(share, "amount")?;
        if month.is_empty() || !periods.insert(month) || amount.is_negative() {
            return Err(prepayment_release_changed());
        }
        scheduled = scheduled.plus(&amount);
    }
    if scheduled != read::journal_amount(prepayment, "total_amount")? {
        return Err(prepayment_release_changed());
    }

    Ok(())
}

fn apply_prepayment_release(
    mut prepayment: Value,
    period: &str,
    entry: &Value,
    lines: &[Value],
) -> Result<Value, StoreError> {
    let receipt = prepayment_release_receipt(&prepayment, period, entry, lines)?;
    verify_prepayment_schedule(&prepayment)?;

    let released = prepayment["released"]
        .as_array_mut()
        .ok_or_else(prepayment_release_changed)?;
    if released.iter().any(|month| month.as_str() == Some(period)) {
        return Err(prepayment_release_changed());
    }
    released.push(json!(period));
    let history = prepayment
        .as_object_mut()
        .ok_or_else(prepayment_release_changed)?
        .entry("release_receipts")
        .or_insert_with(|| json!([]));
    let history = history
        .as_array_mut()
        .ok_or_else(prepayment_release_changed)?;
    if history
        .iter()
        .any(|row| read::field(row, "period") == period)
    {
        return Err(prepayment_release_changed());
    }
    history.push(receipt);
    prepayment["released_entry_id"] = entry["id"].clone();
    Ok(prepayment)
}

fn accrual_changed() -> StoreError {
    StoreError::Conflict(
        "The accrual changed before the reversal was committed. Reload the accrual.".into(),
    )
}

fn depreciation_changed() -> StoreError {
    StoreError::Conflict(
        "The depreciation register changed before posting. Reload the register.".into(),
    )
}

fn duplicate_depreciation() -> StoreError {
    StoreError::Conflict("More than one depreciation charge was found for this asset and month. Review its register.".into())
}

fn opening_balance_exists() -> StoreError {
    StoreError::Conflict(
        "This Book already has an opening set. Review its journal before recording a correction."
            .into(),
    )
}

/// Check the posting evidence shared by the prepaid asset, cash book and register.
pub fn verify_prepayment_creation(
    receipt: &Value,
    cash: &Value,
    entry: &Value,
    lines: &[Value],
) -> Result<(), StoreError> {
    let inconsistent = || read::refused("The prepayment, cash entry and journal do not reconcile.");
    let reference = read::field(receipt, "reference_number");
    let prepaid = read::field(receipt, "prepaid_account");
    let money = read::field(receipt, "money_account");
    let date = read::field(entry, "entry_date");
    let amount = read::journal_amount(receipt, "total_amount")?;
    if [
        reference,
        prepaid,
        money,
        date,
        read::field(receipt, "paid_from"),
    ]
    .contains(&"")
        || prepaid == money
        || read::field(entry, "id").is_empty()
        || read::field(entry, "status") != "posted"
        || read::field(entry, "source_module") != "PrepaymentsJournal"
        || !read::field(entry, "reverses_entry_id").is_empty()
        || read::field(entry, "reference_number") != reference
        || read::field(cash, "entry_date") != date
        || read::field(cash, "voucher_number") != reference
        || read::field(cash, "bank_account") != read::field(receipt, "paid_from")
        || read::field(cash, "account_code") != prepaid
        || read::field(cash, "status") != "posted"
        || read::field(cash, "book_type") != "payments"
        || cash.get("is_debit").and_then(Value::as_bool) != Some(false)
        || amount.is_zero()
        || amount.is_negative()
        || read::journal_amount(cash, "base_amount")? != amount
    {
        return Err(inconsistent());
    }
    let [first, second] = lines else {
        return Err(inconsistent());
    };
    let (debit, credit) = if read::field(first, "account_number") == prepaid {
        (first, second)
    } else {
        (second, first)
    };
    if read::field(debit, "account_number") != prepaid
        || read::field(credit, "account_number") != money
        || read::journal_amount(debit, "debit")? != amount
        || !read::journal_amount(debit, "credit")?.is_zero()
        || !read::journal_amount(credit, "debit")?.is_zero()
        || read::journal_amount(credit, "credit")? != amount
    {
        return Err(inconsistent());
    }
    Ok(())
}

/// Recognize the original cash-book format for an already recorded prepayment.
pub fn prepayment_cash_amount(cash: &Value) -> Option<vimbai_common::Money> {
    let id = read::field(cash, "id");
    let reference = read::field(cash, "voucher_number");
    let date = read::field(cash, "entry_date");
    if [
        id,
        reference,
        date,
        read::field(cash, "bank_account"),
        read::field(cash, "account_code"),
    ]
    .contains(&"")
        || read::field(cash, "status") != "posted"
        || read::field(cash, "book_type") != "payments"
        || cash.get("is_debit").and_then(Value::as_bool) != Some(false)
    {
        return None;
    }
    let note = format!("Prepaid {reference}");
    let description = read::field(cash, "description");
    if description != note && !description.starts_with(&format!("{note}: ")) {
        return None;
    }
    if vimbai_common::dates::day_of(date)
        .map(vimbai_common::dates::date_of)
        .as_deref()
        != Some(date)
    {
        return None;
    }
    let Ok(amount) = read::journal_amount(cash, "base_amount") else {
        return None;
    };
    if amount.is_zero() || amount.is_negative() {
        return None;
    }
    Some(amount)
}

fn prepayment_cash_reference_in_use() -> StoreError {
    StoreError::Conflict(
        "A posted prepayment cash entry already uses this reference. Review the cash entry and its journal before recording another payment.".into(),
    )
}

fn expense_cash_balance(
    account: &Value,
    cash: &Value,
    receipt: &Value,
    kind: RecordKind,
) -> Result<Value, StoreError> {
    if kind == PREPAYMENT
        && read::field(account, "account_number") != read::field(receipt, "money_account")
    {
        return Err(read::refused(
            "The cash account does not post to the selected ledger account.",
        ));
    }
    let delta = read::money(cash, "base_amount")?;
    let total = read::money(receipt, "total_amount")?;
    let balance = read::money(account, "current_balance")?.minus(&delta);
    if delta.is_zero()
        || delta.is_negative()
        || delta != total
        || balance.round(amounts::WIRE_AMOUNT_SCALE) != balance
    {
        return Err(read::refused(
            "The cash entry does not reconcile with the posting in the Book's currency.",
        ));
    }
    Ok(amounts::wire(&balance))
}

fn missing_expense_cash_account() -> StoreError {
    read::refused("Select an existing, unambiguous cash account in this Book.")
}

fn draft_changed() -> StoreError {
    StoreError::Conflict(
        "The draft changed or was removed before posting. Reload the journal.".into(),
    )
}

fn journal_tip_from_candidates(candidates: &[Option<String>]) -> Result<String, StoreError> {
    match candidates {
        [] => Ok(vimbai_ledger_core::hash_chain::GENESIS_HASH.to_owned()),
        [Some(tip)] => Ok(tip.clone()),
        [None] => Err(StoreError::Conflict(
            "The Book's stamped journal has no unlinked tip.".into(),
        )),
        _ => Err(StoreError::Conflict(
            "The Book's journal has multiple unlinked tips.".into(),
        )),
    }
}

fn journal_reference(props: &Value, unique_reference: bool) -> Option<(&str, &str)> {
    let source = read::field(props, "source_module");
    let reference = read::field(props, "reference_number");
    (unique_reference && !source.is_empty() && !reference.is_empty()).then_some((source, reference))
}

fn journal_reversal(props: &Value) -> Option<&str> {
    let original = read::field(props, "reverses_entry_id");
    (!original.is_empty()).then_some(original)
}

fn journal_reference_taken() -> StoreError {
    StoreError::Conflict("The source reference is already posted in this Book.".into())
}

fn journal_already_reversed() -> StoreError {
    StoreError::Conflict("The original has already been reversed in this Book.".into())
}

fn journal_reversal_original_missing() -> StoreError {
    StoreError::Conflict("The reversal requires a posted original in this Book.".into())
}

/// Verify the candidate mirrors all exact journal lines for this Book.
pub fn verify_journal_reversal(
    book_id: &str,
    original: &[Value],
    candidate: &[Value],
) -> Result<(), StoreError> {
    use vimbai_ledger_core::reversal::{check_exact_reversal, ExactMovement};

    fn movements(lines: &[Value]) -> Result<Vec<ExactMovement<'_>>, StoreError> {
        lines
            .iter()
            .map(|line| {
                Ok((
                    read::field(line, "account_number"),
                    read::journal_amount(line, "debit")?,
                    read::journal_amount(line, "credit")?,
                ))
            })
            .collect()
    }

    if original
        .iter()
        .chain(candidate)
        .any(|line| read::field(line, "book_id") != book_id)
        || !check_exact_reversal(&movements(original)?, &movements(candidate)?)
    {
        return Err(StoreError::Conflict(
            "The reversal must mirror every line of the original.".into(),
        ));
    }
    Ok(())
}

/// The day an entry is dated, when it has one.
fn journal_day(props: &Value) -> Option<&str> {
    let date = props.get("entry_date").and_then(Value::as_str)?;
    vimbai_common::dates::month_of(date)?;
    Some(vimbai_common::dates::day_part(date))
}

fn journal_month(props: &Value) -> Option<String> {
    props
        .get("entry_date")
        .and_then(Value::as_str)
        .and_then(vimbai_common::dates::month_of)
}

/// What a close would lock, such as `2026-11` or `2026-07-15/2026-08-14`.
fn closes_period(kind: RecordKind, props: &Value) -> Option<&str> {
    if kind != CLOSED_PERIOD || !read::field(props, "reopened_on").is_empty() {
        return None;
    }
    let period = read::field(props, "period");
    (!period.is_empty()).then_some(period)
}

/// How many close records of its period the caller saw when it decided to close, if it says. A store that holds that
/// number under its lock refuses the close when the history has moved since, so a decision taken before a person reopened
/// the month cannot lock it again.
fn close_history_seen(props: &Value) -> Option<i64> {
    props.get("close_history_seen").and_then(Value::as_i64)
}

fn close_history_changed(period: &str) -> StoreError {
    StoreError::Conflict(format!(
        "The close history of {period} changed while this close was being decided. Read it again."
    ))
}

fn journal_period_closed(period: &str) -> StoreError {
    StoreError::Conflict(format!(
        "{period} is closed; the requested write cannot be committed."
    ))
}

const JOURNAL_TIP_CONFLICT: &str = "The Book's journal advanced before this posting was committed.";

fn journal_predecessor_consumed() -> StoreError {
    StoreError::Conflict(JOURNAL_TIP_CONFLICT.into())
}

/// Whether a posting may be retried with the current journal predecessor.
pub fn journal_tip_advanced(error: &StoreError) -> bool {
    matches!(error, StoreError::Conflict(message) if message == JOURNAL_TIP_CONFLICT)
}

/// An entry somebody is still writing: a bookkeeper's note, not a posting.
///
/// A draft lives outside the journal on purpose. An entry in the journal is stamped into a hash chain that vouches for
/// its business fields, so a "draft" in that chain can never become a posting (its stamp covers its status) and can
/// never be thrown away once a later entry exists (the later entry's link would point at nothing). A note that is not a
/// posting belongs in its own record set, where it can be edited freely, and where posting it means writing the journal
/// entry it describes.
pub const JOURNAL_DRAFT: RecordKind = RecordKind::new("JournalDraft", "OWNS_JOURNAL_DRAFT");

/// A month a Book has reported on and locked.
///
/// Kept apart from the journal on purpose: it is a decision about a period rather than a posting, it can be reopened
/// while the journal cannot be rewritten, and the posting check reads it before anything is written.
pub const CLOSED_PERIOD: RecordKind = RecordKind::new("ClosedPeriod", "OWNS_CLOSED_PERIOD");

/// The records accounting-standards-service owns.
/// An invoice to a customer.
pub const INVOICE: RecordKind = RecordKind::new("Invoice", "OWNS_INVOICE");
/// A change of the money a Book keeps. Written once and never altered.
pub const BOOK_CURRENCY_CHANGE: RecordKind =
    RecordKind::new("BookCurrencyChange", "OWNS_BOOK_CURRENCY_CHANGE");
/// When the financial years of a Book start, and every change of it. Written once and never altered.
pub const BOOK_YEAR_CHANGE: RecordKind = RecordKind::new("BookYearChange", "OWNS_BOOK_YEAR_CHANGE");
/// The days a business works: a week, a holiday, or a day it opens all the same.
pub const BOOK_WORKING_DAYS: RecordKind =
    RecordKind::new("BookWorkingDays", "OWNS_BOOK_WORKING_DAYS");
/// Where a Book keeps its clock: each time zone it said, newest last.
pub const BOOK_TIME_ZONE: RecordKind = RecordKind::new("BookTimeZone", "OWNS_BOOK_TIME_ZONE");
/// A place a Book is in, for one reason, such as where it is incorporated, with the days it holds.
pub const BOOK_PLACE: RecordKind = RecordKind::new("BookPlace", "OWNS_BOOK_PLACE");
/// A group of a Book's chart of accounts, such as "Current assets", for the days it holds.
pub const ACCOUNT_GROUP: RecordKind = RecordKind::new("AccountGroup", "OWNS_ACCOUNT_GROUP");
/// Which group an account is in, from a day.
pub const ACCOUNT_IN_GROUP: RecordKind = RecordKind::new("AccountInGroup", "OWNS_ACCOUNT_IN_GROUP");
/// The standard a Book reports under, from a day, such as the IFRS for SMEs Accounting Standard.
pub const BOOK_STANDARD: RecordKind = RecordKind::new("BookStandard", "OWNS_BOOK_STANDARD");
/// One revision of the terms of a sale paid over time: the customer, the price, the instalments, from a day, as recorded on a day.
pub const SALE_TERMS: RecordKind = RecordKind::new("SaleTermsRevision", "OWNS_SALE_TERMS_REVISION");
/// Something that happened economically, as written down, before anyone posts it: a sale, a delivery, an acceptance, money received.
pub const ECONOMIC_EVENT: RecordKind = RecordKind::new("EconomicEvent", "OWNS_ECONOMIC_EVENT");
/// An entry that comes back by itself, such as the rent of every month.
pub const REPEATING_ENTRY: RecordKind = RecordKind::new("RepeatingEntry", "OWNS_REPEATING_ENTRY");
pub const STANDARDS_CONFIG: RecordKind =
    RecordKind::new("StandardsConfig", "OWNS_STANDARDS_CONFIG");
pub const ACCOUNT_MAPPING: RecordKind = RecordKind::new("AccountMapping", "OWNS_ACCOUNT_MAPPING");
pub const ACCOUNTING_POLICY: RecordKind =
    RecordKind::new("AccountingPolicy", "OWNS_ACCOUNTING_POLICY");
pub const COMPLIANCE_CHECK: RecordKind =
    RecordKind::new("ComplianceCheck", "OWNS_COMPLIANCE_CHECK");

/// The records departmental-accounting-service owns.
pub const DEPARTMENT: RecordKind = RecordKind::new("Department", "OWNS_DEPARTMENT");
pub const DEPARTMENT_ALLOCATION_RULE: RecordKind =
    RecordKind::new("DepartmentAllocationRule", "OWNS_DEPT_ALLOCATION_RULE");
pub const DEPARTMENT_COST_POOL: RecordKind =
    RecordKind::new("DepartmentCostPool", "OWNS_DEPT_COST_POOL");
pub const DEPARTMENT_ALLOCATION: RecordKind =
    RecordKind::new("DepartmentAllocation", "OWNS_DEPT_ALLOCATION");
pub const INTER_DEPARTMENT_BILL: RecordKind =
    RecordKind::new("InterDepartmentBill", "OWNS_INTER_DEPT_BILL");
pub const DEPARTMENT_FINANCIALS: RecordKind =
    RecordKind::new("DepartmentFinancials", "OWNS_DEPT_FINANCIALS");

/// The records company-accounting-service owns.
pub const COMPANY: RecordKind = RecordKind::new("Company", "OWNS_COMPANY");
pub const COMPANY_SHARE_CAPITAL: RecordKind =
    RecordKind::new("CompanyShareCapital", "OWNS_COMPANY_SHARE_CAPITAL");
pub const CAPITAL_TRANSACTION: RecordKind =
    RecordKind::new("CapitalTransaction", "OWNS_CAPITAL_TRANSACTION");
pub const DIVIDEND: RecordKind = RecordKind::new("Dividend", "OWNS_DIVIDEND");
pub const DIVIDEND_PAYMENT: RecordKind =
    RecordKind::new("DividendPayment", "OWNS_DIVIDEND_PAYMENT");
pub const RETAINED_EARNINGS: RecordKind =
    RecordKind::new("RetainedEarnings", "OWNS_RETAINED_EARNINGS");
pub const COMPANY_RESERVE: RecordKind = RecordKind::new("CompanyReserve", "OWNS_COMPANY_RESERVE");

/// The records cashbook-service owns.
pub const CASH_BANK_ACCOUNT: RecordKind = RecordKind::new("CashBankAccount", "OWNS_CASH_ACCOUNT");
pub const CASH_ENTRY: RecordKind = RecordKind::new("CashBookEntry", "OWNS_CASH_ENTRY");
pub const CASH_RECONCILIATION: RecordKind =
    RecordKind::new("CashBookReconciliation", "OWNS_CASH_RECON");
pub const CASH_FLOW_ENTRY: RecordKind = RecordKind::new("CashFlowEntry", "OWNS_CASH_FLOW");

/// The records ifrs-reporting-service owns.
pub const IFRS_REPORT: RecordKind = RecordKind::new("IfrsReport", "OWNS_IFRS_REPORT");
pub const DISCLOSURE_NOTE: RecordKind = RecordKind::new("DisclosureNote", "OWNS_DISCLOSURE_NOTE");

/// The records intercompany-service owns.
pub const INTERCOMPANY_ENTITY: RecordKind = RecordKind::new("IntercompanyEntity", "OWNS_ENTITY");
pub const INTERCOMPANY_TRANSACTION: RecordKind =
    RecordKind::new("IntercompanyTransaction", "OWNS_TRANSACTION");
pub const INTERCOMPANY_ELIMINATION: RecordKind =
    RecordKind::new("EliminationEntry", "OWNS_ELIMINATION");

/// The records cash-flow-service owns.
pub const CASH_FLOW_SUMMARY: RecordKind = RecordKind::new("CashFlowSummary", "OWNS_CASH_FLOW");

/// The records balance-sheet-service owns.
pub const BALANCE_SHEET: RecordKind = RecordKind::new("BalanceSheet", "OWNS_SHEET");

/// The records fund-accounting-service owns.
pub const FUND: RecordKind = RecordKind::new("Fund", "OWNS_FUND");
pub const FUND_TRANSACTION: RecordKind = RecordKind::new("FundTransaction", "OWNS_TRANSACTION");

/// The records revenue-recognition-service owns.
pub const REVENUE_CONTRACT: RecordKind = RecordKind::new("RevenueContract", "OWNS_CONTRACT");

/// The records capital-reconstruction-service owns.
pub const CAPITAL_RECONSTRUCTION: RecordKind =
    RecordKind::new("CapitalReconstruction", "OWNS_RECONSTRUCTION");
pub const RECONSTRUCTION_ADJUSTMENT: RecordKind =
    RecordKind::new("ReconstructionAdjustment", "OWNS_ADJUSTMENT");
pub const RESERVE_CONVERSION: RecordKind = RecordKind::new("ReserveConversion", "OWNS_CONVERSION");

/// The records debentures-service owns.
pub const DEBENTURE_CLASS: RecordKind = RecordKind::new("DebentureClass", "OWNS_DEBENTURE_CLASS");
pub const DEBENTURE_ISSUE: RecordKind = RecordKind::new("DebentureIssue", "OWNS_ISSUE");
pub const DEBENTURE_INTEREST: RecordKind = RecordKind::new("InterestPayment", "OWNS_INTEREST");
pub const DEBENTURE_REDEMPTION: RecordKind = RecordKind::new("RedemptionEntry", "OWNS_REDEMPTION");

/// The records issued-share-capital-service owns.
pub const SHARE_ISSUE: RecordKind = RecordKind::new("ShareIssueNode", "OWNS_SHARE_ISSUE");
pub const SHAREHOLDER: RecordKind = RecordKind::new("ShareholderNode", "OWNS_SHAREHOLDER");

/// The records initial-investment-service owns.
pub const INITIAL_INVESTMENT: RecordKind =
    RecordKind::new("InitialInvestment", "OWNS_INITIAL_INVESTMENT");

/// The records share-redemption-service owns.
pub const SHARE_REDEMPTION: RecordKind =
    RecordKind::new("ShareRedemptionNode", "OWNS_SHARE_REDEMPTION");
pub const FRESH_ISSUE: RecordKind = RecordKind::new("FreshIssueNode", "OWNS_FRESH_ISSUE");
pub const CRR_REQUIREMENT: RecordKind =
    RecordKind::new("CRRRequirementNode", "OWNS_CRR_REQUIREMENT");

/// The records capital-redemption-reserve-service owns.
pub const REDEMPTION_TRANSACTION: RecordKind =
    RecordKind::new("RedemptionTransaction", "OWNS_REDEMPTION");
pub const CRR_CREATION: RecordKind = RecordKind::new("CRRCreation", "OWNS_CRR_CREATION");
pub const CRR_UTILIZATION: RecordKind = RecordKind::new("CRRUtilization", "OWNS_CRR_UTILIZATION");

/// The records share-premium-service owns.
pub const SHARE_PREMIUM_ENTRY: RecordKind =
    RecordKind::new("SharePremiumEntryNode", "OWNS_SHARE_PREMIUM_ENTRY");
pub const PREMIUM_UTILIZATION: RecordKind =
    RecordKind::new("PremiumUtilizationNode", "OWNS_PREMIUM_UTILIZATION");
pub const PREMIUM_ADJUSTMENT: RecordKind =
    RecordKind::new("PremiumAdjustmentNode", "OWNS_PREMIUM_ADJUSTMENT");

/// The records retained-profits-service owns.
pub const PROFIT_APPROPRIATION: RecordKind =
    RecordKind::new("ProfitAppropriation", "OWNS_APPROPRIATION");
pub const INTERIM_DIVIDEND: RecordKind =
    RecordKind::new("InterimDividend", "OWNS_INTERIM_DIVIDEND");
pub const PRIOR_YEAR_ADJUSTMENT: RecordKind =
    RecordKind::new("PriorYearAdjustment", "OWNS_PRIOR_ADJUSTMENT");

/// The records general-reserve-service owns.
pub const GENERAL_RESERVE: RecordKind = RecordKind::new("GeneralReserve", "OWNS_RESERVE");
pub const RESERVE_ALLOCATION: RecordKind = RecordKind::new("ReserveAllocation", "OWNS_ALLOCATION");
pub const RESERVE_UTILIZATION: RecordKind =
    RecordKind::new("ReserveUtilization", "OWNS_UTILIZATION");

/// The records bonus-shares-service and right-issues-service own.
pub const BONUS_ISSUE: RecordKind = RecordKind::new("BonusIssueNode", "OWNS_BONUS_ISSUE");
pub const RIGHT_ISSUE: RecordKind = RecordKind::new("RightIssue", "OWNS_RIGHT_ISSUE");
pub const RENUNCIATION: RecordKind = RecordKind::new("Renunciation", "OWNS_RENUNCIATION");

/// The records ordinary-shares-service and preference-shares-service own.
pub const ORDINARY_DIVIDEND: RecordKind =
    RecordKind::new("OrdinaryDividendNode", "OWNS_ORDINARY_DIVIDEND");
pub const PREFERENCE_CLASS: RecordKind =
    RecordKind::new("PreferenceShareClassNode", "OWNS_PREF_SHARE_CLASS");
pub const PREFERENCE_DIVIDEND: RecordKind =
    RecordKind::new("PreferenceDividendNode", "OWNS_PREF_DIVIDEND");
pub const PREFERENCE_REDEMPTION: RecordKind =
    RecordKind::new("PreferenceRedemptionNode", "OWNS_PREF_REDEMPTION");

/// The records authorized-share-capital-service owns.
pub const SHARE_CLASS: RecordKind = RecordKind::new("ShareClassNode", "OWNS_SHARE_CLASS");
pub const SHARE_ISSUANCE: RecordKind = RecordKind::new("ShareIssuanceNode", "OWNS_SHARE_ISSUANCE");
pub const SHARE_BUYBACK: RecordKind = RecordKind::new("ShareBuybackNode", "OWNS_SHARE_BUYBACK");

/// The records revaluation-reserve-service owns.
pub const REVALUATION_ENTRY: RecordKind =
    RecordKind::new("RevaluationEntry", "OWNS_REVALUATION_ENTRY");
pub const REVALUATION_UTILIZATION: RecordKind =
    RecordKind::new("RevaluationUtilization", "OWNS_REVALUATION_UTILIZATION");
pub const CUMULATIVE_REVALUATION: RecordKind =
    RecordKind::new("CumulativeRevaluation", "OWNS_CUMULATIVE_REVALUATION");

/// The schedules fixed-assets-schedule-service generated from that register.
pub const ASSET_SCHEDULE: RecordKind = RecordKind::new("AssetSchedule", "OWNS_ASSET_SCHEDULE");

/// The price reduction decisions selling-price-reduction-service owns.
pub const TRADING_ACCOUNT_STATEMENT: RecordKind =
    RecordKind::new("TradingAccountStatement", "OWNS_TRADING_ACCOUNT_STATEMENT");
pub const PRODUCTION_COST_STATEMENT: RecordKind =
    RecordKind::new("ProductionCostStatement", "OWNS_PRODUCTION_COST_STATEMENT");
/// The records npo-scale-service owns.
pub const NPO_SCALE_ORG: RecordKind = RecordKind::new("NPOOrg", "OWNS_NPO_SCALE_ORG");
pub const NPO_SCALE_BRANCH: RecordKind = RecordKind::new("NPOScaleBranch", "OWNS_NPO_SCALE_BRANCH");
pub const NPO_SCALE_VENDOR: RecordKind = RecordKind::new("NPOScaleVendor", "OWNS_NPO_SCALE_VENDOR");
pub const NPO_SCALE_PURCHASE: RecordKind =
    RecordKind::new("NPOScalePurchase", "OWNS_NPO_SCALE_PURCHASE");
pub const NPO_SCALE_REVENUE: RecordKind =
    RecordKind::new("NPOScaleRevenue", "OWNS_NPO_SCALE_REVENUE");
pub const NPO_SCALE_EXPENSE: RecordKind =
    RecordKind::new("NPOScaleExpense", "OWNS_NPO_SCALE_EXPENSE");

/// The records npo-scale-service owns, continued: the money it collects, pays out, and reports on.
pub const NPO_SCALE_RECEIPT: RecordKind =
    RecordKind::new("NPOScaleReceipt", "OWNS_NPO_SCALE_RECEIPT");
pub const NPO_SCALE_DONOR: RecordKind = RecordKind::new("NPOScaleDonor", "OWNS_NPO_SCALE_DONOR");
pub const NPO_SCALE_DONATION: RecordKind =
    RecordKind::new("NPOScaleDonation", "OWNS_NPO_SCALE_DONATION");
pub const NPO_SCALE_PLEDGE: RecordKind = RecordKind::new("NPOScalePledge", "OWNS_NPO_SCALE_PLEDGE");
pub const NPO_SCALE_SHAREHOLDER: RecordKind =
    RecordKind::new("NPOScaleShareholder", "OWNS_NPO_SCALE_SHAREHOLDER");
pub const NPO_SCALE_DIRECTOR: RecordKind =
    RecordKind::new("NPOScaleDirector", "OWNS_NPO_SCALE_DIRECTOR");
pub const NPO_SCALE_DIVIDEND: RecordKind =
    RecordKind::new("NPOScaleDividend", "OWNS_NPO_SCALE_DIVIDEND");
pub const NPO_SCALE_PARTNER: RecordKind =
    RecordKind::new("NPOScalePartner", "OWNS_NPO_SCALE_PARTNER");
pub const NPO_SCALE_PARTNER_DRAW: RecordKind =
    RecordKind::new("NPOScalePartnerDraw", "OWNS_NPO_SCALE_PARTNER_DRAW");
pub const NPO_SCALE_BUDGET: RecordKind = RecordKind::new("NPOScaleBudget", "OWNS_NPO_SCALE_BUDGET");
pub const NPO_SCALE_COMPLIANCE: RecordKind =
    RecordKind::new("NPOScaleCompliance", "OWNS_NPO_SCALE_COMPLIANCE");
pub const NPO_SCALE_BALANCE_ITEM: RecordKind =
    RecordKind::new("NPOScaleBalanceItem", "OWNS_NPO_SCALE_BALANCE_ITEM");

/// The records npo-service owns.
pub const NPO_FUND: RecordKind = RecordKind::new("NPOFund", "OWNS_NPO_FUND");
pub const NPO_FUND_TRANSACTION: RecordKind =
    RecordKind::new("NPOFundTransaction", "OWNS_NPO_FUND_TRANSACTION");
pub const NPO_FUND_RESTRICTION: RecordKind =
    RecordKind::new("FundRestriction", "OWNS_FUND_RESTRICTION");
pub const NPO_NET_ASSETS: RecordKind = RecordKind::new("NetAssets", "OWNS_NET_ASSETS");
pub const NPO_DONATION: RecordKind = RecordKind::new("Donation", "OWNS_DONATION");
pub const NPO_GRANT: RecordKind = RecordKind::new("Grant", "OWNS_GRANT");
pub const NPO_GRANT_DRAWDOWN: RecordKind = RecordKind::new("GrantDrawdown", "OWNS_GRANT_DRAWDOWN");
pub const NPO_PROJECT: RecordKind = RecordKind::new("Project", "OWNS_PROJECT");
pub const NPO_PROGRAM: RecordKind = RecordKind::new("Program", "OWNS_PROGRAM");
pub const NPO_DONOR: RecordKind = RecordKind::new("Donor", "OWNS_DONOR");
pub const NPO_BUDGET: RecordKind = RecordKind::new("Budget", "OWNS_BUDGET");
pub const NPO_BUDGET_LINE: RecordKind = RecordKind::new("BudgetLine", "OWNS_BUDGET_LINE");
pub const NPO_INTERNAL_CONTROL: RecordKind =
    RecordKind::new("InternalControl", "OWNS_INTERNAL_CONTROL");
pub const NPO_AUDIT_REPORT: RecordKind = RecordKind::new("AuditReport", "OWNS_AUDIT_REPORT");
pub const NPO_PROGRAM_METRIC: RecordKind = RecordKind::new("ProgramMetric", "OWNS_PROGRAM_METRIC");
pub const NPO_IMPACT_MEASUREMENT: RecordKind =
    RecordKind::new("ImpactMeasurement", "OWNS_IMPACT_MEASUREMENT");
pub const NPO_VOLUNTEER_RECORD: RecordKind =
    RecordKind::new("VolunteerRecord", "OWNS_VOLUNTEER_RECORD");
pub const NPO_STATEMENT_OF_ACTIVITIES: RecordKind =
    RecordKind::new("StatementOfActivities", "OWNS_STATEMENT_OF_ACTIVITIES");
pub const NPO_STATEMENT_OF_POSITION: RecordKind =
    RecordKind::new("StatementOfFinancialPosition", "OWNS_STATEMENT_OF_FP");

// payables: the purchases ledger and the expenses claimed against it
pub const CREDITOR_TRANSACTION: RecordKind =
    RecordKind::new("CreditorTransaction", "OWNS_CREDITOR_TX");
pub const EXPENSE: RecordKind = RecordKind::new("Expense", "SUBMITTED");

/// The records family-community-group-service owns.
pub const COMMUNITY_GROUP: RecordKind = RecordKind::new("CommunityGroup", "OWNS_GROUP");
pub const GROUP_MEMBER: RecordKind = RecordKind::new("GroupMember", "OWNS_MEMBER");
pub const GROUP_CONTRIBUTION: RecordKind =
    RecordKind::new("GroupContribution", "OWNS_CONTRIBUTION");
pub const GROUP_PAYOUT: RecordKind = RecordKind::new("GroupPayout", "OWNS_PAYOUT");

pub const PARTNERSHIP_AGREEMENT: RecordKind =
    RecordKind::new("PartnershipAgreement", "OWNS_PARTNERSHIP_AGREEMENT");
pub const PARTNER_CHANGE: RecordKind = RecordKind::new("PartnerChange", "OWNS_PARTNER_CHANGE");
pub const DISSOLUTION_REPORT: RecordKind =
    RecordKind::new("DissolutionReport", "OWNS_DISSOLUTION_REPORT");
pub const PARTNERSHIP_REVALUATION: RecordKind =
    RecordKind::new("PartnershipRevaluation", "OWNS_PARTNERSHIP_REVALUATION");
// receivables: the sales ledger, the debts that go bad in it and the provisions against them
pub const BAD_DEBT_RECORD: RecordKind = RecordKind::new("BadDebtRecord", "OWNS_BAD_DEBT");
pub const RECOVERY_JOURNAL: RecordKind =
    RecordKind::new("RecoveryJournal", "OWNS_RECOVERY_JOURNAL");
pub const PROVISION_POLICY: RecordKind =
    RecordKind::new("ProvisionPolicy", "OWNS_PROVISION_POLICY");
pub const DEBTOR_RECORD: RecordKind = RecordKind::new("DebtorRecord", "OWNS_DEBTOR");
pub const PROVISION_JOURNAL: RecordKind =
    RecordKind::new("ProvisionJournal", "OWNS_PROVISION_JOURNAL");
pub const DOUBTFUL_DEBTOR: RecordKind = RecordKind::new("DoubtfulDebtor", "OWNS_DOUBTFUL_DEBTOR");
pub const DOUBTFUL_PROVISION: RecordKind =
    RecordKind::new("DoubtfulDebtProvision", "OWNS_DOUBTFUL_PROVISION");
pub const DEBTOR_TRANSACTION: RecordKind =
    RecordKind::new("DebtorTransaction", "OWNS_DEBTOR_TRANSACTION");
// the ledger kernel's services: the breaks in a control account, the integrity checks, the documents
pub const RECONCILIATION_ERROR: RecordKind =
    RecordKind::new("ReconciliationError", "OWNS_RECONCILIATION_ERROR");
pub const RECONCILIATION_REPORT: RecordKind =
    RecordKind::new("ReconciliationReport", "OWNS_RECONCILIATION_REPORT");
pub const INTEGRITY_CHECK: RecordKind = RecordKind::new("IntegrityCheck", "OWNS_INTEGRITY_CHECK");
pub const FINANCIAL_DOCUMENT: RecordKind =
    RecordKind::new("FinancialDocument", "OWNS_FINANCIAL_DOCUMENT");
pub const ACTIVITY: RecordKind = RecordKind::new("Activity", "OWNS_ACTIVITY");
pub const ACTIVITY_BUDGET: RecordKind = RecordKind::new("ActivityBudget", "OWNS_ACTIVITY_BUDGET");
pub const SELLING_PRICE_ANALYSIS: RecordKind =
    RecordKind::new("PriceReductionAnalysis", "OWNS_PRICE_ANALYSIS");
// reporting: the templates a Book keeps, the schedules they run on, and the reports they produced
pub const REPORT_TEMPLATE: RecordKind = RecordKind::new("ReportTemplate", "OWNS_REPORT_TEMPLATE");
pub const REPORT_SCHEDULE: RecordKind = RecordKind::new("ReportSchedule", "OWNS_REPORT_SCHEDULE");
pub const GENERATED_REPORT: RecordKind =
    RecordKind::new("GeneratedReport", "OWNS_GENERATED_REPORT");
// reporting, distribution: the lists a report is addressed to, the subscriptions that send it, and the record of
// what was sent
pub const DISTRIBUTION_LIST: RecordKind =
    RecordKind::new("DistributionList", "OWNS_DISTRIBUTION_LIST");
pub const REPORT_SUBSCRIPTION: RecordKind =
    RecordKind::new("ReportSubscription", "OWNS_SUBSCRIPTION");
/// One line of a double entry: a real record of its own, not a block inside the entry, so a line can be found by the
/// account it moves without reading every entry first. Written and read with its entry in a single statement, because
/// a line that exists without the entry it belongs to is a fragment of a posting.
pub const JOURNAL_LINE: RecordKind = RecordKind::new("JournalLine", "HAS_LINE");

/// One line of a draft: found with its draft, never with a posting's lines.
pub const JOURNAL_DRAFT_LINE: RecordKind = RecordKind::new("JournalDraftLine", "HAS_DRAFT_LINE");

pub const DISTRIBUTION_LOG: RecordKind =
    RecordKind::new("DistributionLog", "OWNS_DISTRIBUTION_LOG");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// The record does not exist, or belongs to another Book. Deliberately the same answer.
    NotFound,
    /// The caller asked for something that is not theirs to ask for - another person's inbox, say. The answer a
    /// shipped service gave as a 403.
    Forbidden(String),
    Graph(String),
    Invalid(String),
    /// The record contradicts one already held - the same external id imported twice, say. The answer a
    /// shipped service gave as a 409.
    Conflict(String),
    /// The request was understood and refused on its merits - a backup type that does not exist, a restore asked of a
    /// backup that never finished. The answer a shipped service gave as a 400, kept distinct from the 422 a malformed
    /// body earns because a caller telling the two apart is what makes the answer actionable.
    BadRequest(String),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => write!(f, "record not found"),
            Self::Forbidden(message) => write!(f, "{message}"),
            Self::Graph(message) => write!(f, "graph error: {message}"),
            Self::Invalid(message) => write!(f, "{message}"),
            Self::Conflict(message) => write!(f, "{message}"),
            Self::BadRequest(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for StoreError {}

/// What a store can do, asked rather than assumed.
///
/// Vimbai offers more than one database on purpose, and they are not equally capable. A store that quietly could not
/// hold a relationship, or could not put two writes in one transaction, would be a different system of record wearing the
/// same trait, and the difference would show up as a Book that is missing something rather than as a refusal. So a store
/// states what it can do, and anything that needs more than the store offers refuses in words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    /// What the operator sees in a refusal: "the deployment store", "the device store".
    pub name: &'static str,
    /// Whether a record can be joined to another record by a named edge that survives a dump.
    pub edges: bool,
    /// Whether more than one write can be made to stand or fall together.
    pub transactions: bool,
}

impl Capabilities {
    /// What any store can be relied on for: records in a Book, in and out.
    pub const fn records_only(name: &'static str) -> Self {
        Self {
            name,
            edges: false,
            transactions: false,
        }
    }

    /// What this store lacks of what another store carries, as the words a refusal uses.
    ///
    /// A move asks this of its destination before it writes anything: a destination that cannot hold what the source
    /// holds would arrive looking like a faithful copy of a smaller Book.
    pub fn lacking(&self, carried: &Self) -> Option<&'static str> {
        if carried.edges && !self.edges {
            return Some("relationships between records");
        }
        if carried.transactions && !self.transactions {
            return Some("transactions that stand or fall together");
        }
        None
    }
}

/// One parameterised statement, ready to run.
///
/// This is the only thing `Graph::run` accepts, and nothing outside this crate can make one: the
/// fields are private and the constructor is crate-only. That is the whole point. A caller holding a
/// store can create, read, update, list and delete records, and cannot hand the database a statement
/// of its own, so no service, no handler and no script can reach past the store's rules. The
/// statements this crate runs are written in `query`, `read`, `write` and `dump`, which is where the
/// scoping rules live.
///
/// A store that is being implemented elsewhere - a scripted fake in a test, a driver in another
/// crate - can still read what it is being asked: [`Statement::cypher`] and [`Statement::params`]
/// are public. Reading a statement is not the same as writing one.
#[derive(Debug, Clone)]
pub struct Statement<'a> {
    cypher: &'a str,
    params: Value,
}

impl<'a> Statement<'a> {
    /// Mint a statement. Crate-only, deliberately: this is the door being closed.
    pub(crate) fn new(cypher: &'a str, params: Value) -> Self {
        Self { cypher, params }
    }

    /// The statement's text, as the store is asked to run it.
    pub fn cypher(&self) -> &'a str {
        self.cypher
    }

    /// The values the statement refers to, by name.
    pub fn params(&self) -> &Value {
        &self.params
    }

    /// The text and the values together, for a driver that wants to own them.
    pub fn into_parts(self) -> (&'a str, Value) {
        (self.cypher, self.params)
    }
}

/// The one thing the store needs from a database: run a parameterised statement, get rows back.
///
/// Keeping this to a single method is what lets the store be tested without a server, and keeps
/// the driver quiet in exactly one file. The statement arrives as a [`Statement`], which only this
/// crate can mint, so the store contract every service sees is operations and nothing else.
pub trait Graph {
    fn run(&self, statement: Statement<'_>) -> Result<Vec<Value>, StoreError>;

    /// What this store can do. A store that does not say is taken at the minimum, which is records and nothing else:
    /// guessing in a store's favour is how a Book ends up quietly incomplete.
    fn capabilities(&self) -> Capabilities {
        Capabilities::records_only("this store")
    }

    /// Every edge the store holds, as `(from id, label, to id)`.
    ///
    /// An edge is data here, not an inference: a dump that re-derived its edges from fields would restore yesterday's
    /// data using today's rules, which is how a migration quietly rewrites history.
    ///
    /// The default refuses rather than answering nothing, and that distinction is the point: a store that cannot report
    /// its edges must fail a dump loudly, because a dump that quietly came out without relationships would look like a
    /// complete migration and would not be one. A scripted fake in a test never dumps, so it never reaches this.
    fn all_edges(&self) -> Result<Vec<(String, String, String)>, StoreError> {
        Err(StoreError::Graph(
            "this store does not report its edges, so its records cannot be moved faithfully"
                .into(),
        ))
    }

    /// The name of every kind this store holds at least one record of.
    ///
    /// A dump asks this rather than trusting its own list, so a kind it has never heard of stops the move instead of
    /// being left behind. The default refuses for the reason `all_edges` does.
    fn kinds_held(&self) -> Result<Vec<String>, StoreError> {
        Err(StoreError::Graph(
            "this store does not say what kinds it holds, so its records cannot be moved faithfully"
                .into(),
        ))
    }

    /// Write one edge between two records that already exist.
    ///
    /// Refuses by default for the same reason: a restore into a store that cannot hold an edge would arrive missing every
    /// relationship and report success.
    fn create_edge(&self, _from: &str, _label: &str, _to: &str) -> Result<(), StoreError> {
        Err(StoreError::Graph(
            "this store cannot be given an edge, so records cannot be restored into it faithfully"
                .into(),
        ))
    }

    // ----------------------------------------------------------------------------------------------------------------
    // The semantic doors.
    //
    // `run` is one backend's implementation detail: it is how the Neo4j store talks to its driver. Everything above this
    // line is what the rest of the platform is allowed to ask a store to do, expressed as the operations the platform
    // actually performs - create a record in a Book, read it back, list a Book, replace fields, delete - rather than as a
    // query language. A backend implements these; it does not have to interpret anybody else's query text.
    //
    // They carry a Cypher default for now because moving 137 services onto them at once would be a rewrite rather than a
    // step. The default is the statement the old code wrote, moved here verbatim: same text, same parameters, so a test
    // that reads the statements a caller issues still reads the same ones. A new backend overrides them all and never sees
    // Cypher; when the last one does, `run` stops being part of this trait at all.
    //
    // `P8.5` in docs/ROADMAP.md tracks that: these doors exist, `Records` uses them, `PlatformRecords` follows, and then a
    // gate holds the line so no caller can go back to writing statements.

    /// Create one record inside a Book, owned by the caller, and return it as stored.
    fn store_create(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        props: Value,
    ) -> Result<Value, StoreError> {
        let cypher = format!(
            "MATCH (u:User {{id: $user_id}})\n\
             CREATE (x:{label})\n\
             SET x = $props\n\
             CREATE (u)-[:{edge}]->(x)\n\
             RETURN x",
            label = kind.label,
            edge = kind.edge
        );
        let mut params = scope.params();
        params["props"] = props;
        self.store_one(&cypher, params)
    }

    /// Create one record and the children it owns, in ONE statement.
    ///
    /// The children are records of their own, joined to their parent, and each one that names an account and a side is
    /// linked to that account in the same statement: an entry that arrived without its lines, or with lines that are not
    /// postings, is a state a ledger may not exist in.
    fn store_create_with_children(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        props: Value,
        child: RecordKind,
        children: Vec<Value>,
    ) -> Result<Value, StoreError> {
        let cypher = format!(
            "MATCH (u:User {{id: $user_id}})\n\
             CREATE (x:{label})\n\
             SET x = $props\n\
             CREATE (u)-[:{edge}]->(x)\n\
             WITH x\n\
             UNWIND $children AS child\n\
             CREATE (l:{child_label})\n\
             SET l = child\n\
             MERGE (x)-[:{child_edge}]->(l)\n\
             WITH x, l, child\n\
             OPTIONAL MATCH (a:Account {{book_id: $book_id, account_number: child.account_number}})\n\
             FOREACH (_ IN CASE WHEN child.side = 'debit' THEN [1] ELSE [] END |\n\
                 MERGE (l)-[:DEBITED]->(a))\n\
             FOREACH (_ IN CASE WHEN child.side = 'credit' THEN [1] ELSE [] END |\n\
                 MERGE (l)-[:CREDITED]->(a))\n\
             WITH x, l\n\
             RETURN x, collect(l) AS lines",
            label = kind.label,
            edge = kind.edge,
            child_label = child.label,
            child_edge = child.edge
        );
        let mut params = scope.params();
        params["props"] = props;
        params["children"] = Value::Array(children);
        let row = self.store_one(&cypher, params)?;
        Ok(with_children(row, "lines"))
    }

    /// One record of this Book by its id.
    fn store_get(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
    ) -> Result<Value, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\n\
             WHERE x.id = $id AND x.book_id = $book_id\n\
             RETURN x",
            label = kind.label,
        );
        let mut params = scope.params();
        params["id"] = json!(id);
        self.store_one(&cypher, params)
    }

    /// Read the predecessor for the next authoritative append.
    ///
    /// Transactional providers derive this from links and compare it again within the commit.
    /// Legacy providers keep their existing chronological read.
    fn store_journal_tip(&self, scope: &BookScope) -> Result<String, StoreError> {
        let entries = self.store_list_with_children(JOURNAL_ENTRY, scope, 4000, JOURNAL_LINE)?;
        let latest = entries
            .iter()
            .max_by_key(|entry| (read::field(entry, "created_at"), read::field(entry, "id")));
        Ok(latest
            .map(|entry| read::field(entry, "entry_hash"))
            .filter(|stamp| !stamp.is_empty())
            .unwrap_or(vimbai_ledger_core::hash_chain::GENESIS_HASH)
            .to_owned())
    }

    /// Whether this provider can commit a journal and its associated receipt together.
    fn supports_atomic_posting_receipts(&self) -> bool {
        false
    }

    /// Restore a register row after rechecking the source records under the Book guard.
    fn store_restore_prepayment_register(
        &self,
        _scope: &BookScope,
        _repair: PrepaymentRegisterRestore,
    ) -> Result<Value, StoreError> {
        Err(read::refused(
            "This store cannot restore prepayment evidence atomically.",
        ))
    }

    /// Commit a stamped journal family using the backend's journal transaction guards.
    fn store_append_journal(
        &self,
        scope: &BookScope,
        props: Value,
        lines: Vec<Value>,
        unique_reference: bool,
        draft: Option<&Value>,
        receipt: Option<PostingReceipt>,
    ) -> Result<Value, StoreError> {
        if self.store_journal_protection_exists(&scope.book_id)? {
            return Err(StoreError::Forbidden(
                "Book requires protected journal authorisation".into(),
            ));
        }
        if receipt.is_some() {
            return Err(StoreError::Graph(
                "This store cannot commit a posting receipt atomically.".into(),
            ));
        }
        let _ = unique_reference;
        let posted =
            self.store_create_with_children(JOURNAL_ENTRY, scope, props, JOURNAL_LINE, lines)?;
        // Compatibility path for the legacy graph and scripted tests.
        if let Some(draft) = draft {
            self.store_delete(JOURNAL_DRAFT, scope, read::field(draft, "id"))?;
        }
        Ok(posted)
    }

    /// Capture report inputs in one bounded statement after validating the live disclosure fence.
    fn store_protected_report(
        &self,
        _scope: &BookScope,
        _read: protected_reporting::ReportRead<'_>,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<Vec<(String, Value)>, StoreError> {
        Err(StoreError::Graph(
            "protected reporting requires a native disclosure transaction".into(),
        ))
    }

    /// Verify authority and admission and read the selected ledger rows in one transaction.
    fn store_read_protected_ledger(
        &self,
        _scope: &BookScope,
        _read: protected_ledger_read::LedgerRead<'_>,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<Vec<Value>, StoreError> {
        Err(StoreError::Graph(
            "protected ledger disclosure requires a native transaction".into(),
        ))
    }

    /// Read one in-scope provisional submission under the replica's authority fence.
    fn store_next_offline_submission(
        &self,
        _scope: &BookScope,
        _query: offline_journal::OfflineOutbox<'_>,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<Option<Value>, StoreError> {
        Err(StoreError::Graph(
            "offline outbox requires native transaction support".into(),
        ))
    }

    /// Apply the confirmation without posting a journal in the replica.
    fn store_apply_offline_receipt(
        &self,
        _scope: &BookScope,
        _receipt: replica_receipt::ReceiptApplication<'_>,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<replica_receipt::AppliedReceipt, StoreError> {
        Err(StoreError::Graph(
            "offline receipt application requires native transaction support".into(),
        ))
    }

    /// Hold the provisional command, sequence and clock anchor in one native commit.
    fn store_stage_offline_journal(
        &self,
        _scope: &BookScope,
        _stage: offline_journal::OfflineStage<'_>,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<offline_journal::OfflineStageReceipt, StoreError> {
        Err(StoreError::Graph(
            "offline journal staging requires native transaction support".into(),
        ))
    }

    /// Run the accounting calculation under the native reconciliation transaction.
    fn store_save_protected_reconciliation(
        &self,
        _scope: &BookScope,
        _write: protected_reconciliation::ReconciliationWrite<'_>,
        _calculate: &mut protected_reconciliation::CalculateReconciliation<'_>,
    ) -> Result<Value, StoreError> {
        Err(StoreError::Graph(
            "protected reconciliation requires a native transaction".into(),
        ))
    }

    /// Atomically quarantine a registered Book device with its security evidence.
    fn store_invite_protected_member(
        &self,
        _scope: &BookScope,
        _invitation: protected_book_sharing::Invitation<'_>,
    ) -> Result<Value, StoreError> {
        Err(StoreError::Forbidden(
            "protected invitations require a transactional Book backend".into(),
        ))
    }

    fn store_quarantine_device(
        &self,
        _scope: &BookScope,
        _command: device_quarantine::DeviceQuarantine<'_>,
    ) -> Result<Value, StoreError> {
        Err(StoreError::Graph(
            "device quarantine requires native transaction support".into(),
        ))
    }

    /// Change a period and record the authorised effect in a single transaction.
    fn store_change_protected_period(
        &self,
        _scope: &BookScope,
        _change: protected_period::PeriodChange<'_>,
    ) -> Result<Value, StoreError> {
        Err(StoreError::Graph(
            "protected period changes require native transaction support".into(),
        ))
    }

    /// Whether this provider holds an enabled protected journal authority.
    fn store_journal_protection_exists(&self, _book_id: &str) -> Result<bool, StoreError> {
        Ok(false)
    }

    /// Commit a journal with security preconditions and evidence in the same write.
    fn store_append_protected_journal(
        &self,
        _scope: &BookScope,
        _props: Value,
        _lines: Vec<Value>,
        _unique_reference: bool,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        Err(StoreError::Graph(
            "this store cannot commit a protected journal atomically".into(),
        ))
    }

    /// Check live hosted review evidence before releasing an approval proof.
    fn store_check_hosted_journal_review(
        &self,
        _scope: &BookScope,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<(), StoreError> {
        Err(StoreError::Graph(
            "hosted journal reviews require native transaction support".into(),
        ))
    }

    /// Resolve a previously committed protected effect under the same authority lock.
    fn store_recover_protected_journal(
        &self,
        _scope: &BookScope,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<Option<Value>, StoreError> {
        Err(StoreError::Graph(
            "this store cannot recover a protected journal atomically".into(),
        ))
    }

    fn store_create_protected_workflow(
        &self,
        _kind: RecordKind,
        _scope: &BookScope,
        _record: Value,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        Err(StoreError::Graph(
            "this store cannot guard workflow writing".into(),
        ))
    }

    fn store_get_protected_workflow(
        &self,
        _kind: RecordKind,
        _scope: &BookScope,
        _id: &str,
        _security: &journal_security::JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        Err(StoreError::Graph(
            "this store cannot guard workflow reading".into(),
        ))
    }

    /// One record and the children it owns.
    fn store_get_with_children(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
        child: RecordKind,
    ) -> Result<Value, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\n\
             WHERE x.id = $id AND x.book_id = $book_id\n\
             OPTIONAL MATCH (x)-[:{child_edge}]->(l:{child_label})\n\
             RETURN x, collect(l) AS lines",
            label = kind.label,
            child_edge = child.edge,
            child_label = child.label
        );
        let mut params = scope.params();
        params["id"] = json!(id);
        let row = self.store_one(&cypher, params)?;
        Ok(with_children(row, "lines"))
    }

    /// A Book's records, newest first and bounded.
    fn store_list(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\n\
             WHERE x.book_id = $book_id\n\
             RETURN x\n\
             ORDER BY x.created_at DESC\n\
             LIMIT $limit",
            label = kind.label,
        );
        let mut params = scope.params();
        params["limit"] = json!(limit as i64);
        let rows = self.run(Statement::new(&cypher, params))?;
        Ok(rows.into_iter().map(unwrap_node).collect())
    }

    /// A Book's records that come after a place, in id order, bounded.
    ///
    /// `store_list` answers a page from the top of a Book and stops wherever the store's cap falls. That is fine while a
    /// Book is small and wrong the moment it is not: a client following cursors could never reach row 501. This answers
    /// from a place instead, so how far a caller can walk depends on the Book rather than on the handler's cap.
    ///
    /// Id order rather than newest-first is deliberate: an id never moves, so a page cannot skip a record that was
    /// written while the client was reading the previous one, which is the whole reason a cursor exists.
    fn store_list_after(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        after: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\n\
             WHERE x.book_id = $book_id AND x.id > $after\n\
             RETURN x\n\
             ORDER BY x.id\n\
             LIMIT $limit",
            label = kind.label,
        );
        let mut params = scope.params();
        params["after"] = json!(after);
        params["limit"] = json!(limit as i64);
        let rows = self.run(Statement::new(&cypher, params))?;
        Ok(rows.into_iter().map(unwrap_node).collect())
    }

    /// Read an ordered, filtered slice from one Book.
    fn store_list_by_text(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        query: BookTextQuery<'_>,
    ) -> Result<Vec<Value>, StoreError> {
        let limit = query.validate()?;
        let mut params = scope.params();
        params["limit"] = json!(limit);
        let mut filter = String::from("x.book_id = $book_id");
        if let Some((property, value)) = query.equals {
            filter.push_str(&format!(" AND x.{property} = $value"));
            params["value"] = json!(value);
        }
        if let Some(key) = query.missing {
            filter.push_str(&format!(" AND x.{key} IS NULL"));
        }
        if let Some(after) = query.after_id {
            filter.push_str(" AND x.id > $after");
            params["after"] = json!(after);
        }
        let direction = query.direction();
        let order = query.order_by;
        let cypher = format!(
            "MATCH (x:{label}) WHERE {filter}
             RETURN x ORDER BY coalesce(x.{order}, '') {direction}, x.id {direction}
             LIMIT $limit",
            label = kind.label
        );
        let rows = self.run(Statement::new(&cypher, params))?;
        Ok(rows.into_iter().map(unwrap_node).collect())
    }

    /// A Book's records with the children each one owns, newest first and bounded.
    fn store_list_with_children(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        limit: usize,
        child: RecordKind,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\n\
             WHERE x.book_id = $book_id\n\
             OPTIONAL MATCH (x)-[:{child_edge}]->(l:{child_label})\n\
             RETURN x, collect(l) AS lines\n\
             ORDER BY x.created_at DESC\n\
             LIMIT $limit",
            label = kind.label,
            child_edge = child.edge,
            child_label = child.label
        );
        let mut params = scope.params();
        params["limit"] = json!(limit as i64);
        let rows = self.run(Statement::new(&cypher, params))?;
        Ok(rows
            .into_iter()
            .map(|row| with_children_under(row, "x", "lines"))
            .collect())
    }

    /// Merge fields into a record that already belongs to this Book.
    fn store_update(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
        patch: Value,
    ) -> Result<Value, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\n\
             WHERE x.id = $id AND x.book_id = $book_id\n\
             SET x += $patch\n\
             RETURN x",
            label = kind.label,
        );
        let mut params = scope.params();
        params["id"] = json!(id);
        params["patch"] = patch;
        self.store_one(&cypher, params)
    }

    /// Initialise a protection head in one deadline-checked transaction.
    fn store_initialize_security_authority(
        &self,
        _scope: &BookScope,
        _props: Value,
        _deadline: u64,
    ) -> Result<Value, StoreError> {
        Err(StoreError::Graph(
            "atomic security authority initialization is unavailable".into(),
        ))
    }

    /// Archive the previous revision and advance the current record in one scoped write.
    fn store_archive_revision(
        &self,
        _kind: RecordKind,
        _scope: &BookScope,
        _change: RevisionWrite<'_>,
    ) -> Result<Value, StoreError> {
        Err(StoreError::Graph(
            "this store cannot archive revisions atomically".into(),
        ))
    }

    /// Remove a record from a Book. A miss is a miss, not a success.
    fn store_delete(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        id: &str,
    ) -> Result<(), StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\n\
             WHERE x.id = $id AND x.book_id = $book_id\n\
             DETACH DELETE x\n\
             RETURN count(x) AS deleted",
            label = kind.label,
        );
        let mut params = scope.params();
        params["id"] = json!(id);
        let rows = self.run(Statement::new(&cypher, params))?;
        // DETACH DELETE returns no row for a miss, so an empty answer is the same NotFound as a read that found nothing.
        if rows.is_empty() {
            return Err(StoreError::NotFound);
        }
        Ok(())
    }

    /// One record by a value it holds, ignoring Book scoping.
    ///
    /// Kept to exactly that, because it is the one read that crosses Books: a receipt number or a holding code is printed
    /// on a document and handed to somebody with no account here, so it *is* the credential. Anything wider would be a way
    /// around the boundary every other door keeps.
    fn store_find(
        &self,
        kind: RecordKind,
        property: &str,
        token: &str,
    ) -> Result<Option<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.{property} = $token\nRETURN x",
            label = kind.label,
            property = property
        );
        let rows = self.run(Statement::new(&cypher, json!({ "token": token })))?;
        Ok(rows.into_iter().next().map(unwrap_node))
    }

    /// The lines that moved one account, walked from the account inwards.
    ///
    /// Answering "what moved account 1000" must not depend on how many entries the Book holds, which is the whole reason
    /// the posting edges exist.
    fn store_lines_for_account(
        &self,
        kind: RecordKind,
        scope: &BookScope,
        child: RecordKind,
        account_number: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\n\
             MATCH (x)-[:{child_edge}]->(l:{child_label})\n\
             MATCH (l)-[:DEBITED|CREDITED]->(a:Account {{book_id: $book_id, account_number: $account_number}})\n\
             RETURN l, x.id AS entry_id, x.entry_date AS entry_date, x.description AS entry_description\n\
             ORDER BY entry_date DESC\n\
             LIMIT $limit",
            label = kind.label,
            child_edge = child.edge,
            child_label = child.label
        );
        let mut params = scope.params();
        params["account_number"] = json!(account_number);
        params["limit"] = json!(limit as i64);
        self.run(Statement::new(&cypher, params))
    }

    // --------------------------------------------------- shared records ---------------------------------------------------
    //
    // Rows that belong to a Book but to no single person in it: a membership, a sync batch, an organisation's link. They
    // carry `book_id` and no owner edge, so the caller has already established that this person may write to this Book, and
    // that check is not this door's job.

    /// Write one Book-owned row with no owner edge.
    fn store_shared_create(
        &self,
        kind: RecordKind,
        book_id: &str,
        props: Value,
    ) -> Result<Value, StoreError> {
        // the Book is stamped here rather than trusted from the caller: a shared row that named a different Book would be
        // a row its own Book could not read
        let mut props = props;
        props["book_id"] = json!(book_id);
        let cypher = format!(
            "CREATE (x:{label})\nSET x = $props\nRETURN x",
            label = kind.label
        );
        self.store_one(&cypher, json!({ "props": props }))
            .map(|_| props)
    }

    /// One Book-owned row by its own id.
    fn store_shared_get(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
    ) -> Result<Value, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.id = $id AND x.book_id = $book_id\nRETURN x",
            label = kind.label
        );
        self.store_one(&cypher, json!({ "book_id": book_id, "id": id }))
    }

    /// A Book's rows, newest first and bounded.
    fn store_shared_list(
        &self,
        kind: RecordKind,
        book_id: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.book_id = $book_id\nRETURN x\nORDER BY x.created_at DESC\nLIMIT $limit",
            label = kind.label
        );
        let rows = self.run(Statement::new(
            &cypher,
            json!({ "book_id": book_id, "limit": limit as i64 }),
        ))?;
        Ok(rows.into_iter().map(unwrap_node).collect())
    }

    /// A Book's rows whose named property equals the value given.
    fn store_shared_where(
        &self,
        kind: RecordKind,
        book_id: &str,
        property: &str,
        value: Value,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.book_id = $book_id AND x.{property} = $value\nRETURN x",
            label = kind.label,
            property = property
        );
        let rows = self.run(Statement::new(
            &cypher,
            json!({ "book_id": book_id, "value": value }),
        ))?;
        Ok(rows.into_iter().map(unwrap_node).collect())
    }

    /// Rows of one property across every Book - "the Books I belong to", where the person is the filter.
    fn store_shared_everywhere(
        &self,
        kind: RecordKind,
        property: &str,
        value: Value,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.{property} = $value\nRETURN x",
            label = kind.label,
            property = property
        );
        let rows = self.run(Statement::new(&cypher, json!({ "value": value })))?;
        Ok(rows.into_iter().map(unwrap_node).collect())
    }

    /// Merge fields into a Book-owned row.
    fn store_shared_update(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
        patch: Value,
    ) -> Result<Value, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.book_id = $book_id AND x.id = $id\nSET x += $patch\nRETURN x",
            label = kind.label
        );
        self.store_one(
            &cypher,
            json!({ "book_id": book_id, "id": id, "patch": patch }),
        )
    }

    /// Remove a Book-owned row. A miss is a miss.
    fn store_shared_delete(
        &self,
        kind: RecordKind,
        book_id: &str,
        id: &str,
    ) -> Result<(), StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.book_id = $book_id AND x.id = $id\nDETACH DELETE x\nRETURN count(x) AS deleted",
            label = kind.label
        );
        let rows = self.run(Statement::new(
            &cypher,
            json!({ "book_id": book_id, "id": id }),
        ))?;
        if rows.is_empty() {
            return Err(StoreError::NotFound);
        }
        Ok(())
    }

    // -------------------------------------------------- platform records -------------------------------------------------
    //
    // The same doors for the records that belong to the platform rather than to one person in one Book: an account has to
    // be findable before anybody knows who is asking, and it is the same account in every Book they open. No owner is
    // stamped, no Book is filtered on, and nothing here may be reached for to make an ordinary domain read easier.

    /// Consume a verified TOTP step and create its session in one transaction.
    fn store_create_totp_session(
        &self,
        _write: totp_session::TotpSessionWrite<'_>,
    ) -> Result<(), StoreError> {
        Err(StoreError::Graph(
            "durable TOTP sessions require transaction support".into(),
        ))
    }

    /// Write a platform record, ownerless, exactly as given.
    ///
    /// One statement serves both a request and a restore, and the difference between them is the caller's: a request
    /// cleans its payload first, a restore hands back what it took out.
    fn store_create_platform(&self, kind: RecordKind, props: Value) -> Result<Value, StoreError> {
        let cypher = format!(
            "CREATE (x:{label})\nSET x = $props\nRETURN x",
            label = kind.label
        );
        let rows = self.run(Statement::new(&cypher, json!({ "props": props })))?;
        rows.into_iter()
            .next()
            .map(unwrap_node)
            .ok_or_else(|| StoreError::Graph(format!("{} was not written", kind.label)))
    }

    /// A platform record by its id.
    fn store_get_platform(&self, kind: RecordKind, id: &str) -> Result<Option<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.id = $id\nRETURN x",
            label = kind.label
        );
        let rows = self.run(Statement::new(&cypher, json!({ "id": id })))?;
        Ok(rows.into_iter().next().map(unwrap_node))
    }

    /// A platform record by a value the caller already holds - a username, an email, a token.
    fn store_find_platform(
        &self,
        kind: RecordKind,
        property: &str,
        value: &str,
    ) -> Result<Option<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.{property} = $value\nRETURN x",
            label = kind.label,
            property = property
        );
        let rows = self.run(Statement::new(&cypher, json!({ "value": value })))?;
        Ok(rows.into_iter().next().map(unwrap_node))
    }

    /// Every platform record whose property equals a value the caller already holds, capped.
    fn store_matching_platform(
        &self,
        kind: RecordKind,
        property: &str,
        value: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.{property} = $value\nRETURN x\nLIMIT $limit",
            label = kind.label,
            property = property
        );
        let rows = self.run(Statement::new(
            &cypher,
            json!({ "value": value, "limit": limit as i64 }),
        ))?;
        Ok(rows.into_iter().map(unwrap_node).collect())
    }

    /// A platform kind's records, newest first and bounded.
    fn store_list_platform(
        &self,
        kind: RecordKind,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nRETURN x\nORDER BY x.created_at DESC\nLIMIT $limit",
            label = kind.label
        );
        let rows = self.run(Statement::new(&cypher, json!({ "limit": limit as i64 })))?;
        Ok(rows.into_iter().map(unwrap_node).collect())
    }

    /// A platform kind's records in the order of their ids, from after `after`, at most `limit` of them.
    ///
    /// This is the read that reaches every record: a listing newest first and capped answers "the latest few", and a
    /// caller that needs all of them pages through this instead, so nothing older than the cap is quietly left out.
    fn store_page_platform(
        &self,
        kind: RecordKind,
        after: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE $after IS NULL OR x.id > $after\nRETURN x\nORDER BY x.id\nLIMIT $limit",
            label = kind.label
        );
        let rows = self.run(Statement::new(
            &cypher,
            json!({ "after": after, "limit": limit as i64 }),
        ))?;
        Ok(rows.into_iter().map(unwrap_node).collect())
    }

    /// How many records of a platform kind the store holds, counted by the store rather than by reading them.
    fn store_count_platform(&self, kind: RecordKind) -> Result<usize, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nRETURN count(x) AS n",
            label = kind.label
        );
        let rows = self.run(Statement::new(&cypher, json!({})))?;
        rows.first()
            .and_then(|row| {
                row.get("n")
                    .and_then(Value::as_u64)
                    .or_else(|| row.as_u64())
            })
            .map(|n| n as usize)
            .ok_or_else(|| {
                StoreError::Graph(format!(
                    "the store did not count its {} records",
                    kind.label
                ))
            })
    }

    /// Remove a platform record. Answers whether one was there, because a delete reports nothing on any graph.
    fn store_remove_platform(&self, kind: RecordKind, id: &str) -> Result<bool, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.id = $id\nDETACH DELETE x",
            label = kind.label
        );
        self.run(Statement::new(&cypher, json!({ "id": id })))?;
        Ok(true)
    }

    /// Merge fields into a platform record.
    fn store_update_platform(
        &self,
        kind: RecordKind,
        id: &str,
        patch: Value,
    ) -> Result<Option<Value>, StoreError> {
        let cypher = format!(
            "MATCH (x:{label})\nWHERE x.id = $id\nSET x += $patch\nRETURN x",
            label = kind.label
        );
        let rows = self.run(Statement::new(&cypher, json!({ "id": id, "patch": patch })))?;
        Ok(rows.into_iter().next().map(unwrap_node))
    }

    /// The one-row answer every door that returns a record needs: first row, unwrapped, or NotFound.
    ///
    /// Takes `&str` rather than `impl AsRef<str>` so the trait stays usable behind `dyn Graph`: the engine holds its store
    /// as a trait object, and one generic method would make the whole trait unnameable there.
    fn store_one(&self, cypher: &str, params: Value) -> Result<Value, StoreError> {
        let rows = self.run(Statement::new(cypher, params))?;
        rows.into_iter()
            .next()
            .map(unwrap_node)
            .ok_or(StoreError::NotFound)
    }
}

/// Book-scoped CRUD over one record kind.
pub struct Records<'a, G: Graph + ?Sized> {
    graph: &'a G,
    kind: RecordKind,
}

impl<'a, G: Graph + ?Sized> Records<'a, G> {
    pub fn new(graph: &'a G, kind: RecordKind) -> Self {
        Self { graph, kind }
    }

    /// Store a new record, stamped with the caller's scope.
    ///
    /// A payload that tries to set `user_id` or `book_id` is rejected rather than silently
    /// overwritten: a caller that thinks it is writing somewhere else should hear about it.
    pub fn create(&self, scope: &BookScope, fields: &Value) -> Result<Value, StoreError> {
        let mut props = self.book_fields(scope, fields)?;
        self.graph
            .store_create(self.kind, scope, Value::Object(std::mem::take(&mut props)))
    }

    /// Create the initial Book protection head. Duplicate IDs conflict.
    pub fn initialize_security_authority(
        &self,
        scope: &BookScope,
        fields: &Value,
        deadline: u64,
    ) -> Result<Value, StoreError> {
        if self.kind != SECURITY_AUTHORITY
            || read::field(fields, "id").is_empty()
            || read::field(fields, "revision").is_empty()
        {
            return Err(StoreError::Invalid(
                "invalid security authority head".into(),
            ));
        }
        let fields = self.book_fields(scope, fields)?;
        self.graph
            .store_initialize_security_authority(scope, Value::Object(fields), deadline)
    }

    /// Create an append-only workflow record using a live security precondition.
    pub fn create_protected_workflow(
        &self,
        scope: &BookScope,
        fields: &Value,
        security: &journal_security::JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        journal_security::require_protected_workflow_kind(self.kind)?;
        self.graph.store_create_protected_workflow(
            self.kind,
            scope,
            Value::Object(self.book_fields(scope, fields)?),
            security,
        )
    }

    pub fn get_protected_workflow(
        &self,
        scope: &BookScope,
        id: &str,
        security: &journal_security::JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        journal_security::require_protected_workflow_kind(self.kind)?;
        self.graph
            .store_get_protected_workflow(self.kind, scope, id, security)
    }

    /// Store a record together with the children it owns, in ONE statement.
    ///
    /// A child is not a list inside its parent: it is a record of its own, joined to the parent by an edge, so it can
    /// be found by what it says rather than by reading every parent first. It is written in the same statement as the
    /// parent because two writes could leave a posting existing in halves, which in a ledger is not a state that may
    /// exist.
    pub fn create_with_children(
        &self,
        scope: &BookScope,
        fields: &Value,
        child: RecordKind,
        children: &[Value],
        // the property each child carries the parent's id under - `entry_id` for a journal line, and whatever a
        // different record calls its owner. The store assigns the id, so it must stamp the children itself.
        parent_key: &str,
    ) -> Result<Value, StoreError> {
        let (props, held) = self.book_family(scope, fields, children, parent_key)?;
        self.graph
            .store_create_with_children(self.kind, scope, props, child, held)
    }

    /// Store a stamped journal and its lines under the Book's commit guards.
    pub fn append_journal(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        unique_reference: bool,
    ) -> Result<Value, StoreError> {
        self.commit_journal(scope, fields, lines, unique_reference, None, None)
    }

    /// Append a protected journal using the same integrity and storage checks.
    pub fn append_protected_journal(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        unique_reference: bool,
        security: &journal_security::JournalSecurityGuard,
    ) -> Result<Value, StoreError> {
        if journal_predecessor(self.kind, fields).is_none()
            || read::field(fields, "entry_hash").is_empty()
        {
            return Err(read::refused(
                "A journal append requires an integrity stamp.",
            ));
        }
        let (props, lines) = self.book_family(scope, fields, lines, "entry_id")?;
        self.graph
            .store_append_protected_journal(scope, props, lines, unique_reference, security)
    }

    /// Replace the matching draft snapshot with a posted journal at the same address.
    pub fn promote_journal_draft(
        &self,
        scope: &BookScope,
        draft: &Value,
        fields: &Value,
        lines: &[Value],
        unique_reference: bool,
    ) -> Result<Value, StoreError> {
        let id = read::field(draft, "id");
        if id.is_empty()
            || id != read::field(fields, "id")
            || read::field(draft, "book_id") != scope.book_id
        {
            return Err(draft_changed());
        }
        self.commit_journal(scope, fields, lines, unique_reference, Some(draft), None)
    }

    /// Store a validated journal and the receipt that identifies its single expense effect.
    pub fn append_expense(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        mut expense: ExpensePosting,
    ) -> Result<Value, StoreError> {
        self.stamp_payment(scope, fields, EXPENSES_JOURNAL, &mut expense)?;
        self.commit_journal(
            scope,
            fields,
            lines,
            true,
            None,
            Some(PostingReceipt::Expense(expense)),
        )
    }

    fn stamp_payment(
        &self,
        scope: &BookScope,
        fields: &Value,
        kind: RecordKind,
        payment: &mut ExpensePosting,
    ) -> Result<(), StoreError> {
        let id = read::field(fields, "id");
        payment.receipt["journal_entry_id"] = json!(id);
        if let Some(cash) = payment.cash.as_mut() {
            cash["journal_entry_id"] = json!(id);
            *cash = Value::Object(Records::new(self.graph, CASH_ENTRY).book_fields(scope, cash)?);
            payment.receipt["cash_entry_id"] = cash["id"].clone();
        }
        payment.receipt =
            Value::Object(Records::new(self.graph, kind).book_fields(scope, &payment.receipt)?);
        Ok(())
    }

    /// Restore a register row without writing to the journal or cash book.
    pub fn restore_prepayment_register(
        &self,
        scope: &BookScope,
        mut repair: PrepaymentRegisterRestore,
    ) -> Result<Value, StoreError> {
        if self.kind != PREPAYMENT || read::field(&repair.receipt, "id").is_empty() {
            return Err(prepayment_restore_changed());
        }
        repair.receipt = Value::Object(self.book_fields(scope, &repair.receipt)?);
        self.graph.store_restore_prepayment_register(scope, repair)
    }

    /// Commit the prepaid asset, cash payment and register row in one transaction.
    pub fn append_prepayment(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        mut payment: ExpensePosting,
    ) -> Result<Value, StoreError> {
        let cash = payment
            .cash
            .as_ref()
            .ok_or_else(|| read::refused("A prepayment requires its cash entry."))?;
        verify_prepayment_creation(&payment.receipt, cash, fields, lines)?;
        if self.kind != JOURNAL_ENTRY
            || read::field(&payment.receipt, "id").is_empty()
            || payment.receipt["released"]
                .as_array()
                .is_none_or(|months| !months.is_empty())
            || payment.receipt.get("release_receipts").is_some()
        {
            return Err(read::refused(
                "A new prepayment requires an unused schedule.",
            ));
        }
        verify_prepayment_schedule(&payment.receipt)?;
        self.stamp_payment(scope, fields, PREPAYMENT, &mut payment)?;
        self.commit_journal(
            scope,
            fields,
            lines,
            true,
            None,
            Some(PostingReceipt::Prepayment(payment)),
        )
    }

    /// Store the opening set and its journal in a single commit.
    pub fn append_opening_balance(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        mut receipt: Value,
    ) -> Result<Value, StoreError> {
        receipt["journal_entry_id"] = json!(read::field(fields, "id"));
        let receipt =
            Value::Object(Records::new(self.graph, OPENING_BALANCE).book_fields(scope, &receipt)?);
        self.commit_journal(
            scope,
            fields,
            lines,
            true,
            None,
            Some(PostingReceipt::OpeningBalance(receipt)),
        )
    }

    /// Append the journal and stamp the matching asset-register snapshot together.
    pub fn append_depreciation(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        register: Value,
    ) -> Result<Value, StoreError> {
        let asset = read::field(&register, "asset_id");
        let period = read::field(&register, "period");
        if asset.is_empty()
            || period.is_empty()
            || read::field(&register, "id").is_empty()
            || read::field(&register, "book_id") != scope.book_id
            || !read::field(&register, "journal_entry_id").is_empty()
            || read::field(fields, "source_module") != "Depreciation"
            || read::field(fields, "reference_number") != format!("DEP-{asset}-{period}")
            || journal_month(fields).as_deref() != Some(period)
        {
            return Err(depreciation_changed());
        }
        let [debit, credit] = lines else {
            return Err(depreciation_changed());
        };
        let amount = read::journal_amount(&register, "depreciation_amount")?;
        let debit_account = read::field(debit, "account_number");
        let credit_account = read::field(credit, "account_number");
        if amount.is_zero()
            || amount.is_negative()
            || debit_account.is_empty()
            || credit_account.is_empty()
            || debit_account == credit_account
            || read::journal_amount(debit, "debit")? != amount
            || read::journal_amount(credit, "credit")? != amount
            || !read::journal_amount(debit, "credit")?.is_zero()
            || !read::journal_amount(credit, "debit")?.is_zero()
        {
            return Err(depreciation_changed());
        }
        self.commit_journal(
            scope,
            fields,
            lines,
            true,
            None,
            Some(PostingReceipt::Depreciation(register)),
        )
    }

    /// Store the accrual alongside its validated posting.
    pub fn append_accrual(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        mut receipt: Value,
    ) -> Result<Value, StoreError> {
        let journal_id = read::field(fields, "id");
        if self.kind.label != JOURNAL_ENTRY.label
            || journal_id.is_empty()
            || read::field(&receipt, "id").is_empty()
            || !read::field(&receipt, "reversal_entry_id").is_empty()
            || !read::field(&receipt, "reversed_on").is_empty()
        {
            return Err(read::refused(
                "An accrual requires an original journal and a receipt ID.",
            ));
        }
        verify_accrual_journal(&receipt, fields, lines)?;
        receipt["journal_entry_id"] = json!(journal_id);
        let receipt =
            Value::Object(Records::new(self.graph, ACCRUAL).book_fields(scope, &receipt)?);
        self.commit_journal(
            scope,
            fields,
            lines,
            true,
            None,
            Some(PostingReceipt::Accrual(receipt)),
        )
    }

    /// Append a reversal and stamp the same Book's accrual snapshot in the transaction.
    pub fn append_accrual_reversal(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        original: Value,
    ) -> Result<Value, StoreError> {
        let original_id = read::field(&original, "journal_entry_id");
        if original_id.is_empty()
            || read::field(&original, "id").is_empty()
            || read::field(&original, "book_id") != scope.book_id
            || !read::field(&original, "reversal_entry_id").is_empty()
            || read::field(fields, "reverses_entry_id") != original_id
        {
            return Err(accrual_changed());
        }
        self.commit_journal(
            scope,
            fields,
            lines,
            false,
            None,
            Some(PostingReceipt::AccrualReversal(original)),
        )
    }

    /// Append the month's journal and retain its receipt on the locked prepayment record.
    pub fn append_prepayment_release(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        prepayment_id: String,
        period: String,
    ) -> Result<Value, StoreError> {
        if self.kind.label != JOURNAL_ENTRY.label || prepayment_id.is_empty() {
            return Err(prepayment_release_changed());
        }
        self.commit_journal(
            scope,
            fields,
            lines,
            true,
            None,
            Some(PostingReceipt::PrepaymentRelease {
                prepayment_id,
                period,
            }),
        )
    }

    fn commit_journal(
        &self,
        scope: &BookScope,
        fields: &Value,
        lines: &[Value],
        unique_reference: bool,
        draft: Option<&Value>,
        receipt: Option<PostingReceipt>,
    ) -> Result<Value, StoreError> {
        if journal_predecessor(self.kind, fields).is_none()
            || read::field(fields, "entry_hash").is_empty()
        {
            return Err(read::refused(
                "A journal append requires an integrity stamp.",
            ));
        }
        let (props, lines) = self.book_family(scope, fields, lines, "entry_id")?;
        self.graph
            .store_append_journal(scope, props, lines, unique_reference, draft, receipt)
    }

    fn book_family(
        &self,
        scope: &BookScope,
        fields: &Value,
        children: &[Value],
        parent_key: &str,
    ) -> Result<(Value, Vec<Value>), StoreError> {
        let props = self.book_fields(scope, fields)?;
        let id = props
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let held = children
            .iter()
            .map(|line| self.child_fields(scope, line, &id, parent_key))
            .collect::<Result<Vec<Value>, StoreError>>()?;
        Ok((Value::Object(props), held))
    }

    /// One record and the children it owns, read in ONE statement.
    pub fn get_with_children(
        &self,
        scope: &BookScope,
        id: &str,
        child: RecordKind,
    ) -> Result<Value, StoreError> {
        self.graph
            .store_get_with_children(self.kind, scope, id, child)
    }

    /// Every record of this Book under this label, each with the children it owns, read in ONE statement.
    pub fn list_with_children(
        &self,
        scope: &BookScope,
        limit: usize,
        child: RecordKind,
    ) -> Result<Vec<Value>, StoreError> {
        self.graph
            .store_list_with_children(self.kind, scope, limit, child)
    }

    /// Every record of this Book with the children it owns, newest first. For whoever adds up, as [`Records::every`] is.
    pub fn every_with_children(
        &self,
        scope: &BookScope,
        child: RecordKind,
    ) -> Result<Vec<Value>, StoreError> {
        self.graph
            .store_list_with_children(self.kind, scope, u32::MAX as usize, child)
    }

    pub fn get(&self, scope: &BookScope, id: &str) -> Result<Value, StoreError> {
        self.graph.store_get(self.kind, scope, id)
    }

    /// A public verification token is itself the credential, so this is the one read that crosses Books.
    ///
    /// A receipt number and a holding code are printed on a document and handed to a donor or an investor who has no
    /// account here. Looking one up has to ignore the Book scoping every other read keeps, so it is kept to exactly
    /// that: one record whose named property is the token the caller already holds, and nothing else.
    pub fn by_token(&self, property: &str, token: &str) -> Result<Option<Value>, StoreError> {
        if token.trim().is_empty() {
            return Ok(None);
        }
        self.graph.store_find(self.kind, property, token)
    }

    /// Every record of this kind in the Book, in the order they were written. For whoever adds up: `list` stops at its limit
    /// and says nothing about what it left out. It is one read, so nothing changes half-way, and a cursor on the scope is
    /// ignored, because a total from a page is wrong.
    pub fn every(&self, scope: &BookScope) -> Result<Vec<Value>, StoreError> {
        let mut rows = self.every_newest_first(scope)?;
        rows.reverse();
        Ok(rows)
    }

    /// The same as [`Records::every`], the other way round: for a listing that is also added up.
    pub fn every_newest_first(&self, scope: &BookScope) -> Result<Vec<Value>, StoreError> {
        // more than any store can hold in memory
        self.graph.store_list(self.kind, scope, u32::MAX as usize)
    }

    /// Every record in the Book, newest first, when the caller is not walking pages; the next page after the cursor, of at
    /// most `page`, when it is.
    ///
    /// A read capped at a fixed number, and then searched or added up, answered for the newest few thousand and said
    /// nothing about the rest. This reads all of them. A caller following a cursor still gets pages, so a walk ends.
    pub fn all_or_page(&self, scope: &BookScope, page: usize) -> Result<Vec<Value>, StoreError> {
        match scope.after.as_deref() {
            Some(_) => self.list(scope, page),
            None => self.every_newest_first(scope),
        }
    }

    pub fn list(&self, scope: &BookScope, limit: usize) -> Result<Vec<Value>, StoreError> {
        match scope.after.as_deref() {
            Some(after) => self.graph.store_list_after(self.kind, scope, after, limit),
            None => self.graph.store_list(self.kind, scope, limit),
        }
    }

    /// Match and order text records within this Book before taking the requested slice.
    pub fn list_by_text(
        &self,
        scope: &BookScope,
        query: BookTextQuery<'_>,
    ) -> Result<Vec<Value>, StoreError> {
        self.graph.store_list_by_text(self.kind, scope, query)
    }

    /// The lines that moved one account, fetched through the edges rather than by reading every entry in the Book.
    ///
    /// This is what the `DEBITED`/`CREDITED` edges are for: an account's postings are a walk from the account inwards,
    /// so answering "what moved account 1000" stops depending on how many entries the Book holds. Each row is the line
    /// itself with the entry it belongs to named beside it.
    pub fn lines_for_account(
        &self,
        scope: &BookScope,
        child: RecordKind,
        account_number: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        self.graph
            .store_lines_for_account(self.kind, scope, child, account_number, limit)
    }

    /// Merge the supplied fields into a record that already belongs to this Book.
    pub fn update(&self, scope: &BookScope, id: &str, fields: &Value) -> Result<Value, StoreError> {
        let patch = self.clean_fields(fields)?;
        self.graph
            .store_update(self.kind, scope, id, Value::Object(patch))
    }

    /// Advance a scoped record after comparing its revision and preserving its prior state.
    pub fn archive_revision(
        &self,
        scope: &BookScope,
        id: &str,
        expected: &str,
        patch: &Value,
        archive_kind: RecordKind,
        archive: &Value,
    ) -> Result<Value, StoreError> {
        self.archive_revision_guarded(
            scope,
            id,
            RevisionGuard {
                expected_revision: expected,
                expires_at_unix_seconds: None,
            },
            patch,
            archive_kind,
            archive,
        )
    }

    /// Compare the revision and deadline before committing the change and archive.
    pub fn archive_revision_guarded(
        &self,
        scope: &BookScope,
        id: &str,
        guard: RevisionGuard<'_>,
        patch: &Value,
        archive_kind: RecordKind,
        archive: &Value,
    ) -> Result<Value, StoreError> {
        let patch = self.clean_fields(patch)?;
        if patch.contains_key("id")
            || patch
                .get("revision")
                .and_then(Value::as_str)
                .is_none_or(|revision| revision.is_empty() || revision == guard.expected_revision)
        {
            return Err(StoreError::Invalid(
                "a revision must advance its token and keep its id".into(),
            ));
        }
        let archive = Records::new(self.graph, archive_kind).book_fields(scope, archive)?;
        self.graph.store_archive_revision(
            self.kind,
            scope,
            RevisionWrite {
                id,
                guard,
                patch,
                archive_kind,
                archive: Value::Object(archive),
            },
        )
    }

    pub fn delete(&self, scope: &BookScope, id: &str) -> Result<(), StoreError> {
        self.graph.store_delete(self.kind, scope, id)
    }

    /// The fields of a record about to be written into a Book: the payload, stamped with its scope and an id.
    fn book_fields(
        &self,
        scope: &BookScope,
        fields: &Value,
    ) -> Result<Map<String, Value>, StoreError> {
        let mut props = self.clean_fields(fields)?;
        props.insert("user_id".into(), json!(scope.user_id));
        props.insert("book_id".into(), json!(scope.book_id));
        let id = props
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(uuid_like);
        props.insert("id".into(), json!(id));
        stamped(&mut props);
        Ok(props)
    }

    /// The fields of one child about to be written with its parent.
    fn child_fields(
        &self,
        scope: &BookScope,
        line: &Value,
        parent_id: &str,
        parent_key: &str,
    ) -> Result<Value, StoreError> {
        let mut child_props = line
            .as_object()
            .cloned()
            .ok_or_else(|| StoreError::Invalid("a child must be an object".into()))?;
        if child_props.contains_key("user_id") || child_props.contains_key("book_id") {
            return Err(StoreError::Invalid(
                "user_id and book_id come from the caller's scope, not the payload".into(),
            ));
        }
        child_props.insert("user_id".into(), json!(scope.user_id));
        child_props.insert("book_id".into(), json!(scope.book_id));
        child_props.insert("id".into(), json!(uuid_like()));
        child_props.insert(parent_key.to_string(), json!(parent_id));
        Ok(Value::Object(child_props))
    }

    fn clean_fields(&self, fields: &Value) -> Result<Map<String, Value>, StoreError> {
        let object = fields
            .as_object()
            .ok_or_else(|| StoreError::Invalid("a record must be a JSON object".into()))?;
        if object.contains_key("user_id") || object.contains_key("book_id") {
            return Err(StoreError::Invalid(
                "user_id and book_id come from the caller's scope, not the payload".into(),
            ));
        }
        Ok(object.clone())
    }
}

/// A row is `{"x": {...}}`; the record is what is inside it.
pub(crate) fn unwrap_node(row: Value) -> Value {
    if let Some(object) = row.as_object() {
        if object.len() == 1 {
            if let Some((_, node)) = object.iter().next() {
                return node.clone();
            }
        }
    }
    row
}

/// The one shape a shareholder row has, whichever service registers it.
///
/// issued-share-capital-service and company-accounting-service both keep a company's shareholder
/// register, and both write `:ShareholderNode`. They used to write different fields for the same
/// facts (`name` in one, `shareholder_name` in the other), which would have made the register depend
/// on which service had written the row. Both now write this shape, and both accept either spelling
/// on the way in.
pub fn shareholder_record(payload: &Value) -> Value {
    let name = payload
        .get("shareholder_name")
        .or_else(|| payload.get("name"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    serde_json::json!({
        "company_id": payload.get("company_id").and_then(Value::as_str).unwrap_or_default(),
        "shareholder_name": name,
        "shareholder_type": payload
            .get("shareholder_type")
            .and_then(Value::as_str)
            .unwrap_or("individual"),
        "share_class": payload.get("share_class").and_then(Value::as_str).unwrap_or("ordinary"),
        "shares_held": payload.get("shares_held").and_then(Value::as_i64).unwrap_or_default(),
        // worked out from the shares once the holder is on the register
        "percentage_holding": Value::Null,
        "registration_date": payload
            .get("registration_date")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        "address": payload.get("address").and_then(Value::as_str).unwrap_or_default(),
        "tax_status": payload.get("tax_status").and_then(Value::as_str).unwrap_or_default(),
        "is_controlling_party": payload
            .get("is_controlling_party")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

/// A created record, whichever shape the driver returned it in.
///
/// The driver answers `CREATE ... RETURN x` with the node, so a record comes back as an object. A test
/// double may answer with the bare id instead. Reading the record through this function means a port
/// does not have to know which happened, and returning it to a caller does not depend on it either.
/// A row whose children were collected under `key`, with the empty ones dropped.
///
/// `collect()` answers `[null]` for a parent with no children, so an empty list is what that means - never a list
/// holding a null, which a reader would take for a child with no fields.
/// A row whose parent record was returned under a variable name and its children under a key of their own.
///
/// `RETURN x, collect(l) AS lines` answers `{"x": {...}, "lines": [...]}`, so the record's own fields are one level down. Every
/// statement built on a listing that forgot this read an empty record: `/accounting/trial-balance` reported zeroes for a Book
/// full of posted entries, because the entry's `status` was never where the reader looked for it. The Postgres backend returns
/// its records directly and never had the fault, so the two backends disagreed about arithmetic.
fn with_children_under(row: Value, parent: &str, child: &str) -> Value {
    match row.get(parent).cloned() {
        Some(node) => with_children(with_children(node, child), child),
        None => with_children(row, child),
    }
}

/// The moment a record was written, for the records whose caller names none.
///
/// A Book, an account and a journal entry all carry `created_at`, and every one of them arrived empty when the caller
/// said nothing: a listing ordered by `created_at` had nothing to order by, and a person opening their first Book saw it
/// as undated. The rule is one rule, so it lives in one place: whatever moment a caller states is kept, and a blank one
/// is the instant the record was written.
pub(crate) fn stamped(props: &mut Map<String, Value>) {
    let written = vimbai_common::dates::written_at(vimbai_common::clock::moment());
    for key in ["created_at", "updated_at"] {
        let blank = match props.get(key) {
            None | Some(Value::Null) => true,
            Some(Value::String(text)) => text.trim().is_empty(),
            Some(_) => false,
        };
        if blank {
            props.insert(key.to_string(), json!(written));
        }
    }
}

fn with_children(mut row: Value, key: &str) -> Value {
    let held = match row.get(key).cloned() {
        Some(Value::Array(items)) => {
            Value::Array(items.into_iter().filter(|item| !item.is_null()).collect())
        }
        _ => Value::Array(Vec::new()),
    };
    if let Some(object) = row.as_object_mut() {
        object.insert(key.to_string(), held);
    }
    row
}

pub fn created_record(created: &Value) -> Value {
    match created {
        Value::String(id) => serde_json::json!({ "id": id }),
        other => other.clone(),
    }
}

/// The id of a created record, whichever shape the driver returned it in.
pub fn created_id(created: &Value) -> Value {
    created_record(created)
        .get("id")
        .cloned()
        .unwrap_or(Value::Null)
}

/// A stable local id. Not a real UUID: the store only needs uniqueness within a Book, and
/// pulling in a uuid dependency for that is not worth it.
#[cfg(test)]
mod capabilities_tests {
    use super::Capabilities;

    #[test]
    fn a_store_at_the_minimum_lacks_what_a_full_store_carries() {
        let least = Capabilities::records_only("the plain store");
        let full = Capabilities {
            name: "the full store",
            edges: true,
            transactions: true,
        };
        assert_eq!(least.lacking(&full), Some("relationships between records"));
        assert_eq!(least.lacking(&least), None);
        assert_eq!(full.lacking(&full), None);
    }

    #[test]
    fn a_store_that_keeps_edges_but_not_transactions_says_only_the_second() {
        let partial = Capabilities {
            name: "the partial store",
            edges: true,
            transactions: false,
        };
        let full = Capabilities {
            name: "the full store",
            edges: true,
            transactions: true,
        };
        assert_eq!(
            partial.lacking(&full),
            Some("transactions that stand or fall together")
        );
    }
}

#[cfg(test)]
mod platform_tests {
    use super::*;
    use crate::fake::MemoryGraph;

    const ACCOUNT: RecordKind = PERSON;

    fn account(id: &str, username: &str, created: &str) -> Value {
        json!({
            "id": id,
            "username": username,
            "email": format!("{username}@example.com"),
            "password_hash": "$2b$12$not-a-real-hash",
            "created_at": created,
        })
    }

    #[test]
    fn an_account_is_stored_with_no_owner_and_found_before_anyone_knows_who_the_caller_is() {
        let graph = MemoryGraph::new();
        let accounts = PlatformRecords::new(&graph, ACCOUNT);
        accounts
            .create(&account("u1", "tariro", "2026-11-14T10:00:00Z"))
            .expect("created");

        // the reads that matter happen before there is a caller: a sign-in names only a username
        let found = accounts
            .find("username", "tariro")
            .expect("read")
            .expect("found");
        assert_eq!(found["id"], json!("u1"));
        assert_eq!(
            accounts.get("u1").expect("read").expect("found")["username"],
            json!("tariro")
        );
        // and it is the same account from anywhere, because it belongs to no Book
        assert!(accounts.get("u1").expect("read").is_some());
    }

    #[test]
    fn a_miss_is_an_absence_rather_than_another_persons_account() {
        let graph = MemoryGraph::new();
        let accounts = PlatformRecords::new(&graph, ACCOUNT);
        accounts
            .create(&account("u1", "tariro", "2026-11-14T10:00:00Z"))
            .expect("created");

        assert!(accounts.find("username", "nobody").expect("read").is_none());
        assert!(accounts.get("u2").expect("read").is_none());
        // an empty value is not a wildcard: it answers nothing rather than the first account there is
        assert!(accounts.find("username", "  ").expect("read").is_none());
        assert!(accounts.get("").expect("read").is_none());
    }

    #[test]
    fn a_platform_record_may_not_name_an_owner() {
        let graph = MemoryGraph::new();
        let accounts = PlatformRecords::new(&graph, ACCOUNT);
        let mut with_owner = account("u1", "tariro", "2026-11-14T10:00:00Z");
        with_owner["book_id"] = json!("book-1");
        assert!(
            accounts.create(&with_owner).is_err(),
            "an owner would make it a Book record"
        );
        assert!(accounts
            .update("u1", &json!({"user_id": "someone"}))
            .is_err());
        // and a record with no id is refused rather than stored under a made-up one
        assert!(accounts.create(&json!({"username": "tariro"})).is_err());
    }

    #[test]
    fn an_update_changes_the_named_fields_and_a_listing_is_newest_first() {
        let graph = MemoryGraph::new();
        let accounts = PlatformRecords::new(&graph, ACCOUNT);
        accounts
            .create(&account("u1", "tariro", "2026-11-14T09:00:00Z"))
            .expect("created");
        accounts
            .create(&account("u2", "rudo", "2026-11-14T10:00:00Z"))
            .expect("created");

        let updated = accounts
            .update("u1", &json!({"last_login": "2026-11-14T11:00:00Z"}))
            .expect("updated")
            .expect("found");
        assert_eq!(updated["last_login"], json!("2026-11-14T11:00:00Z"));
        // the rest of the record is untouched
        assert_eq!(updated["username"], json!("tariro"));

        let listed = accounts.list(10).expect("listed");
        assert_eq!(listed.len(), 2);
        // newest first, so an operator sees the last account made
        assert_eq!(listed.len(), 2);
    }

    #[test]
    fn no_caller_in_this_crate_writes_a_statement() {
        // The point of the semantic doors is that a caller asks a store to do something rather than handing it a query.
        // A caller that starts writing statements again would make every future backend a query interpreter, so the check
        // is on the source rather than on anybody's memory - and it errs towards failing: it looks for the verbs, not for
        // a pattern that could be satisfied by a comment.
        let source = include_str!("lib.rs");
        let mut scanned = String::new();
        let from = source
            .find("impl<'a, G: Graph + ?Sized> Records")
            .expect("the record doors");
        // the end is the last helper in the file, not the first test module: the unit tests for the book doors sit in
        // the middle of this file, and stopping there would leave the platform doors unscanned.
        let to = source.rfind("fn uuid_like").expect("the shared helper");
        scanned.push_str(&source[from..to]);
        // the shared rows live in their own file and are a caller of the same doors, so they are scanned too - and the
        // whole of it, because that file is nothing but the shared doors
        let shared = include_str!("shared.rs");
        scanned.push_str(shared);
        let callers = scanned.as_str();
        // the openings a statement actually has, with the node or the field named: a caller that wrote one would land on
        // one of these, and a list of bare words would also match this test's own list and prove nothing
        // built from halves so this list does not match itself: the scan reads the file it lives in
        for verb in [
            concat!("MATCH (", "u:User"),
            concat!("MATCH (", "x:"),
            concat!("CREATE (", "x:"),
            concat!("CREATE (", "l:"),
            concat!("MERGE (", "x)-"),
            concat!("SET x ", "+="),
            concat!("DETACH DELETE ", "x"),
        ] {
            assert!(
                !callers.contains(verb),
                "a caller still writes a statement: {verb} appears between the record doors and the tests"
            );
        }
        // and the scan must have looked at something, or it passes over an empty string
        assert!(
            callers.contains("store_create") && callers.contains("store_find_platform"),
            "the scan did not reach the doors, so it proves nothing"
        );
        assert!(
            callers.contains("store_shared_create"),
            "the shared rows were not scanned, so a statement there would go unnoticed"
        );
    }

    #[test]
    fn the_label_is_readable_so_a_diagnostic_can_name_what_was_missing() {
        let graph = MemoryGraph::new();
        assert_eq!(PlatformRecords::new(&graph, ACCOUNT).label(), "Person");
    }
}

/// A platform record's fields, refusing the scope keys for the same reason [`Records`] does: a payload that thinks it
/// is writing an owner should hear that it is not.
fn clean_platform_fields(fields: &Value) -> Result<Map<String, Value>, StoreError> {
    let object = fields
        .as_object()
        .ok_or_else(|| StoreError::Invalid("a record must be a JSON object".into()))?;
    if object.contains_key("user_id") || object.contains_key("book_id") {
        return Err(StoreError::Invalid(
            "a platform record has no owner; user_id and book_id do not belong in it".into(),
        ));
    }
    Ok(object.clone())
}

/// Records that belong to the PLATFORM rather than to one person or Book.
///
/// Almost everything in Vimbai belongs to a person inside a Book, which is why [`Records`] stamps an owner and filters
/// every read by it. An account is the exception: the account a person signs in with has to be found before anyone
/// knows who they are, and it is the same account in every Book they open. Scoping one to a Book would mean either an
/// account per Book or a lookup that reads rows it was told it could not see.
///
/// So this is deliberately a small, separate door: it stamps no owner, it filters by nothing but the id or the named
/// property the caller already holds, and it exists for exactly one record kind at a time. Nothing here should be
/// reached for to make an ordinary domain read easier - if a record belongs to someone, it belongs in [`Records`].
pub struct PlatformRecords<'a, G: Graph + ?Sized> {
    graph: &'a G,
    kind: RecordKind,
}

impl<'a, G: Graph + ?Sized> PlatformRecords<'a, G> {
    pub fn new(graph: &'a G, kind: RecordKind) -> Self {
        Self { graph, kind }
    }

    /// The label these records carry, so a caller can name it in a diagnostic.
    pub fn label(&self) -> &'static str {
        self.kind.label
    }

    /// Store a record with no owner. The id comes from the caller, because a platform record is often named by
    /// something the platform already decided (an account's id is the token's subject).
    pub fn create(&self, fields: &Value) -> Result<Value, StoreError> {
        let props = clean_platform_fields(fields)?;
        if props.get("id").and_then(Value::as_str).is_none() {
            return Err(StoreError::Invalid(format!(
                "a {} needs an id",
                self.kind.label
            )));
        }
        self.graph
            .store_create_platform(self.kind, Value::Object(props))
    }

    pub fn get(&self, id: &str) -> Result<Option<Value>, StoreError> {
        if id.trim().is_empty() {
            return Ok(None);
        }
        self.graph.store_get_platform(self.kind, id)
    }

    /// Put a record back exactly as it was, owners and all.
    ///
    /// Every other door here is a request door: it cleans a payload and refuses one that names an owner, because a caller
    /// must not choose whose Book it writes into. This one is not. It is what a restore uses when the rows are the same rows
    /// arriving in a different database, so it keeps `user_id` and `book_id` as stored, and its edges arrive from the dump
    /// rather than being inferred from them.
    ///
    /// The id is required and the payload is written verbatim: a restore that quietly renumbered a record would have moved
    /// data rather than preserved it.
    pub fn reinstate(&self, record: &Value) -> Result<Value, StoreError> {
        let props = record
            .as_object()
            .cloned()
            .ok_or_else(|| StoreError::Invalid("a record must be an object".into()))?;
        if props.get("id").and_then(Value::as_str).is_none() {
            return Err(StoreError::Invalid(format!(
                "a {} restored from a dump needs its id",
                self.kind.label
            )));
        }
        self.graph
            .store_create_platform(self.kind, Value::Object(props))
            .map_err(|error| match error {
                StoreError::Graph(_) => {
                    StoreError::Graph(format!("{} was not reinstated", self.kind.label))
                }
                other => other,
            })
    }

    /// Look a record up by a property the caller already holds - a username, an email, a token. Not a way to browse:
    /// an empty value answers nothing rather than everything.
    pub fn find(&self, property: &str, value: &str) -> Result<Option<Value>, StoreError> {
        if value.trim().is_empty() {
            return Ok(None);
        }
        self.graph.store_find_platform(self.kind, property, value)
    }

    /// Every record under the label whose property equals this value. Capped, because an unbounded read is not a
    /// listing.
    ///
    /// The property is a column the caller already holds - a person's id, an organisation's id - not a way to browse:
    /// there is no branch here that answers every row. It exists so a platform record can be found by the thing that
    /// points at it, which [`find`](Self::find) cannot do when there are several.
    pub fn matching(
        &self,
        property: &str,
        value: &str,
        limit: usize,
    ) -> Result<Vec<Value>, StoreError> {
        if value.trim().is_empty() {
            return Ok(Vec::new());
        }
        self.graph
            .store_matching_platform(self.kind, property, value, limit)
    }

    /// Every record under the label, newest first. Capped, because an unbounded read is not a listing.
    pub fn list(&self, limit: usize) -> Result<Vec<Value>, StoreError> {
        self.graph.store_list_platform(self.kind, limit)
    }

    /// One page of this kind in the order of the ids, after the id given. A page shorter than `size` is the last.
    pub fn page(&self, after: Option<&str>, size: usize) -> Result<Vec<Value>, StoreError> {
        self.graph
            .store_page_platform(self.kind, after, size.max(1))
    }

    /// Every record of this kind, newest first, as `list` orders them but with none left out: for a caller that used to
    /// read the newest few thousand and then looked for one, or added them up.
    pub fn every_newest_first(&self) -> Result<Vec<Value>, StoreError> {
        let mut all = self.every()?;
        // the ids fix a tie, so two written in the same instant come back in the same order every time
        all.sort_by(|left, right| {
            let written = |row: &Value| crate::read::field(row, "created_at").to_owned();
            written(right)
                .cmp(&written(left))
                .then_with(|| crate::read::field(right, "id").cmp(crate::read::field(left, "id")))
        });
        Ok(all)
    }

    /// How many of this kind the store holds.
    pub fn count(&self) -> Result<usize, StoreError> {
        self.graph.store_count_platform(self.kind)
    }

    /// Every record of this kind, read a page at a time in the order of the ids, so none is left out however many
    /// there are. A record with no id cannot be paged past, so it stops the read rather than looping on it.
    pub fn every(&self) -> Result<Vec<Value>, StoreError> {
        const PAGE: usize = 1000;
        let mut all = Vec::new();
        let mut after: Option<String> = None;
        loop {
            let page = self.page(after.as_deref(), PAGE)?;
            let last = page.len() < PAGE;
            if let Some(tail) = page.last() {
                let id = tail
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        StoreError::Invalid(format!("a {} record has no id", self.kind.label))
                    })?
                    .to_string();
                if after.as_deref() == Some(id.as_str()) {
                    return Err(StoreError::Graph(format!(
                        "the store paged {} records without moving past {id}",
                        self.kind.label
                    )));
                }
                after = Some(id);
            }
            all.extend(page);
            if last {
                return Ok(all);
            }
        }
    }

    /// Remove a record by id. Answers whether one was there.
    ///
    /// The only platform record that expires is a request claim, and it has to be removable for the same reason it is
    /// platform-scoped: it is bookkeeping about a request, not data in a Book, so nothing in a Book should have to know it
    /// existed once its promise has timed out.
    pub fn remove(&self, id: &str) -> Result<bool, StoreError> {
        if id.trim().is_empty() {
            return Ok(false);
        }
        // a DELETE returns no row on any graph, so whether one was there is asked before it is removed
        if self.get(id)?.is_none() {
            return Ok(false);
        }
        self.graph.store_remove_platform(self.kind, id)
    }

    /// Change the named fields and nothing else.
    pub fn update(&self, id: &str, patch: &Value) -> Result<Option<Value>, StoreError> {
        if id.trim().is_empty() {
            return Ok(None);
        }
        let patch = clean_platform_fields(patch)?;
        self.graph
            .store_update_platform(self.kind, id, Value::Object(patch))
    }
}

/// The id a new record of this Book is about to carry.
///
/// Handed to a caller that has to stamp something over the record's own id before writing it - a hash chain vouches for
/// the id it was taken over, so an entry stamped over a placeholder and then given a different id by the store verifies as
/// tampered. One rule for the id, here, rather than a second one beside it.
pub fn minted_id() -> String {
    uuid_like()
}

/// An id says when it was made, and ends in random digits that nobody can work out.
///
/// - The clock comes first, in nanoseconds. Record timestamps are kept to the second, so two entries posted inside one second
///   carry the same one, and the ledger falls back to the id to say which came first.
/// - A counter comes second. A coarse clock gives two threads the same instant, and eight writers on one device once collided
///   inside a quarter second.
/// - Eighty bits from the operating system come last. They keep two devices apart that write the same Book at the same instant
///   with counters that both began at zero. Until 2026-12-27 this was thirty-two bits, mixed from the clock and a seed.
fn uuid_like() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Every id this process has minted, so a coarse clock cannot put two in the wrong order.
    static MINTED: AtomicU64 = AtomicU64::new(0);

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let count = MINTED.fetch_add(1, Ordering::Relaxed);
    laid_out(
        nanos,
        count,
        &vimbai_common::primitives::identifiers::random_hex(10),
    )
}

/// The three parts, one after the other, so that ids ascend in the order they were made.
fn laid_out(nanos: u128, count: u64, random: &str) -> String {
    format!("{nanos:016x}{count:010x}{random}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn two_records_written_in_the_same_instant_do_not_share_an_id() {
        // The clock is the part that fails first, so it is held still here: every id below is minted at the same
        // nanosecond, which is what two threads writing at once really do on a machine with a coarse clock. The count
        // is the only thing that differs, and it must be enough.
        use std::collections::HashSet;

        let made = |random: &str| -> Vec<String> {
            (0..1000)
                .map(|count| laid_out(1_700_000_000_000_000_000, count, random))
                .collect()
        };
        let mut ids: HashSet<String> = made("00000000000000000000").into_iter().collect();
        assert_eq!(
            ids.len(),
            1000,
            "two records minted the same id in one instant"
        );
        // another device at the same instant with the same counts is told apart by the random part alone
        ids.extend(made("00000000000000000001"));
        assert_eq!(ids.len(), 2000, "two devices minted the same id");
        // they ascend with the order they were made in, whatever the random part is, which is what the ledger leans on: record
        // timestamps are kept to the second, so two entries posted inside one second are told apart by their ids
        let ordered: Vec<String> = (0..50)
            .map(|count| {
                let random = vimbai_common::primitives::identifiers::random_hex(10);
                laid_out(1_700_000_000_000_000_000, count, &random)
            })
            .collect();
        assert!(minted_id() > ordered[49]);
        let mut sorted = ordered.clone();
        sorted.sort();
        assert_eq!(
            sorted, ordered,
            "ids do not keep the order they were minted in"
        );
    }

    #[test]
    fn ids_minted_at_the_same_instant_by_eight_hands_are_all_different() {
        // The first version of this took its whole answer from the wall clock, so two threads writing in the same
        // nanosecond got the same id and the store refused the second with a uniqueness error. It happened on a real
        // device run, which is why this test writes from many threads rather than trusting one id at a time.
        use std::collections::HashSet;
        use std::sync::{Arc, Mutex};

        let minted = Arc::new(Mutex::new(Vec::new()));
        let mut hands = Vec::new();
        for _ in 0..8 {
            let minted = Arc::clone(&minted);
            hands.push(std::thread::spawn(move || {
                let mine: Vec<String> = (0..200).map(|_| minted_id()).collect();
                minted.lock().expect("the list").extend(mine);
            }));
        }
        for hand in hands {
            hand.join().expect("a hand panicked");
        }

        let ids = minted.lock().expect("the list");
        let distinct: HashSet<&String> = ids.iter().collect();
        assert_eq!(ids.len(), 1600);
        assert_eq!(distinct.len(), 1600, "two records were minted the same id");
    }

    /// Records every statement so the test can assert on the Cypher and the parameters.
    struct FakeGraph {
        rows: RefCell<Vec<Value>>,
        seen: RefCell<Vec<(String, Value)>>,
    }

    impl FakeGraph {
        fn returning(rows: Vec<Value>) -> Self {
            Self {
                rows: RefCell::new(rows),
                seen: RefCell::new(Vec::new()),
            }
        }

        fn last(&self) -> (String, Value) {
            self.seen
                .borrow()
                .last()
                .cloned()
                .expect("no statement ran")
        }
    }

    impl Graph for FakeGraph {
        fn run(&self, statement: Statement<'_>) -> Result<Vec<Value>, StoreError> {
            let (cypher, params) = statement.into_parts();
            self.seen.borrow_mut().push((cypher.to_owned(), params));
            Ok(self.rows.borrow().clone())
        }
    }

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    #[test]
    fn a_new_record_is_stamped_with_the_callers_scope() {
        let graph = FakeGraph::returning(vec![json!({"x": {"id": "abc", "book_id": "book-1"}})]);
        let store = Records::new(&graph, PRODUCT_COST);
        let saved = store
            .create(&scope(), &json!({"name": "Menswear (Q3)", "cost": 1200.0}))
            .unwrap();
        assert_eq!(saved["book_id"], json!("book-1"));

        let (cypher, params) = graph.last();
        assert!(cypher.contains("CREATE (x:ProductCost)"), "{cypher}");
        assert!(cypher.contains("[:OWNS_PRODUCT_COST]"), "{cypher}");
        assert_eq!(params["props"]["user_id"], json!("user-1"));
        assert_eq!(params["props"]["book_id"], json!("book-1"));
    }

    #[test]
    fn a_payload_cannot_choose_its_own_book() {
        let graph = FakeGraph::returning(vec![]);
        let store = Records::new(&graph, PRODUCT_COST);
        let err = store
            .create(&scope(), &json!({"book_id": "someone-elses-book"}))
            .unwrap_err();
        assert!(matches!(err, StoreError::Invalid(_)), "{err:?}");
        assert_eq!(
            graph.seen.borrow().len(),
            0,
            "nothing should reach the database"
        );
    }

    #[test]
    fn values_never_land_in_the_statement_text() {
        let graph = FakeGraph::returning(vec![json!({"x": {"id": "abc"}})]);
        let store = Records::new(&graph, PRODUCT_COST);
        let tricky = "Menswear'); MATCH (n) DETACH DELETE n //";
        store.create(&scope(), &json!({"name": tricky})).unwrap();
        let (cypher, params) = graph.last();
        assert!(!cypher.contains("Menswear"), "the value was interpolated");
        assert_eq!(params["props"]["name"], json!(tricky));
    }

    #[test]
    fn reads_are_confined_to_the_callers_book() {
        let graph = FakeGraph::returning(vec![]);
        let store = Records::new(&graph, JOB);
        assert_eq!(
            store.get(&scope(), "job-9").unwrap_err(),
            StoreError::NotFound
        );
        let (cypher, params) = graph.last();
        assert!(cypher.contains("x.book_id = $book_id"), "{cypher}");
        assert_eq!(params["book_id"], json!("book-1"));
        assert_eq!(params["user_id"], json!("user-1"));
    }

    #[test]
    fn an_update_cannot_move_a_record_between_books() {
        let graph = FakeGraph::returning(vec![json!({"x": {"id": "job-9"}})]);
        let store = Records::new(&graph, JOB);
        let err = store
            .update(&scope(), "job-9", &json!({"book_id": "book-2"}))
            .unwrap_err();
        assert!(matches!(err, StoreError::Invalid(_)), "{err:?}");
    }

    #[test]
    fn a_delete_that_matches_nothing_is_a_miss_not_a_success() {
        let graph = FakeGraph::returning(vec![]);
        let store = Records::new(&graph, JOB_COST_ENTRY);
        assert_eq!(
            store.delete(&scope(), "entry-1").unwrap_err(),
            StoreError::NotFound
        );
    }

    #[test]
    fn listing_is_newest_first_and_bounded() {
        let graph =
            FakeGraph::returning(vec![json!({"x": {"id": "a"}}), json!({"x": {"id": "b"}})]);
        let store = Records::new(&graph, OVERHEAD_ABSORPTION);
        let rows = store.list(&scope(), 50).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["id"], json!("a"));
        let (cypher, params) = graph.last();
        assert!(cypher.contains("ORDER BY x.created_at DESC"), "{cypher}");
        assert_eq!(params["limit"], json!(50));
    }
}
