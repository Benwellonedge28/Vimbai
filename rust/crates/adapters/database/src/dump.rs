#![forbid(unsafe_code)]
//! Moving a Book's records out of one store and into another.
//!
//! The store is a trait so a deployment can be given a different database without the 138 services noticing. That is
//! only worth anything if the data can move too, and moving it is not the same problem as reading it: a dump has to be
//! faithful without knowing what any record means.
//!
//! So this module records records and edges as they are, and restores them as they were. It does not re-derive
//! relationships from fields. Two reasons, both learned the hard way elsewhere in this tree: a re-derivation is a second
//! copy of a rule, and a copy drifts; and a dump that only carries what today's rules would rebuild cannot restore a
//! store written by yesterday's.
//!
//! The format is JSON Lines - one record per line, then one edge per line - because it streams, it diffs, and a human
//! can read it when something goes wrong at three in the morning.

use serde_json::{json, Value};

use crate::*;
use crate::{Graph, PlatformRecords, RecordKind, StoreError};

/// Every record kind the platform stores.
///
/// A kind missing from here cannot be moved, so the list is held by a test that reads the constants out of this crate's
/// source rather than trusting anybody to remember.
pub const KINDS: &[RecordKind] = &[
    PERSON,
    IDEMPOTENCY_CLAIM,
    ACCESS_POLICY,
    ACCESS_POLICY_REVISION,
    ACCESS_POLICY_PROPOSAL,
    ACCESS_POLICY_APPROVAL_VOTE,
    ACCESS_ATTEMPT,
    SECURITY_AUTHORITY,
    SECURITY_AUTHORITY_REVISION,
    PRODUCT_COST,
    OVERHEAD_ABSORPTION,
    JOB,
    JOB_COST_ENTRY,
    INSURANCE_CLAIM,
    APPROPRIATION,
    APPROPRIATION_TX,
    TRADING_ACCOUNT,
    CASH_ACCOUNT,
    CASH_SUGGESTION,
    TAX_RATE,
    TAX_REGISTRATION,
    TAX_TRANSACTION,
    TAX_RETURN,
    WITHHOLDING_ENTRY,
    TAX_REPORT,
    DEFERRED_TAX,
    TAX_OBLIGATION,
    TAX_STRATEGY,
    EQUITY_TRANSACTION,
    EQUITY_STATEMENT,
    CASH_FLOW_STATEMENT,
    TREASURY_SNAPSHOT,
    COST_CALCULATION,
    APPORTIONMENT_RULE,
    APPORTIONMENT_RESULT,
    ABSORPTION_RATE,
    OAR_ANALYSIS,
    CVP_ANALYSIS,
    FIXED_ASSET,
    BOOK_BUDGET,
    DEPRECIATION_ENTRY,
    PAYROLL_RUN,
    PAY_RUN,
    PAY_RUN_REVISION,
    ASSET_DISPOSAL,
    INTANGIBLE_ASSET,
    AMORTIZATION_ENTRY,
    DISPOSAL_GROUP,
    DISPOSAL_ASSET,
    IMPAIRMENT_TEST,
    LEASE_TERMINATION,
    TERMINATION_SETTLEMENT,
    DEBT_LOAN,
    TREASURY_COMPLIANCE_CHECK,
    SOVEREIGN_ACCOUNT,
    SOVEREIGN_DEBT,
    FISCAL_POSITION,
    TREASURY_REPORT,
    RISK_EXPOSURE,
    VAR_RESULT,
    STRESS_SCENARIO,
    STRESS_RESULT,
    TREASURY_POLICY,
    POLICY_LIMIT,
    POLICY_CHECK,
    TREASURY_CASH_FLOW,
    TREASURY_CASH_POSITION,
    CASH_TRANSFER,
    LIQUIDITY_POSITION,
    PETTY_CASH_FUND,
    ROLLING_FORECAST,
    SCENARIO,
    SENSITIVITY_ANALYSIS,
    SCENARIO_MODEL,
    MODELING_RULE,
    WHAT_IF_RESULT,
    SENSITIVITY_MODEL_RESULT,
    ZERO_BASED_PACKAGE,
    PERSONAL_RECURRING,
    PERSONAL_DEBT,
    PERSONAL_PAYMENT,
    PERSONAL_INVESTMENT,
    PERSONAL_TRADE,
    PERSONAL_TAX_BRACKET,
    FINANCIAL_GOAL,
    INCOME_SOURCE,
    LEGACY_DEBT_ITEM,
    INVESTMENT_PORTFOLIO,
    INVESTMENT_HOLDING,
    PERFORMANCE_METRIC,
    TRADE_INSTRUMENT,
    CONTINUE_SHUTDOWN_DECISION,
    PETTY_CASH_ENTRY,
    PETTY_CASH_TRANSACTION,
    PETTY_CASH_VOUCHER,
    PETTY_CASH_REPLENISHMENT,
    BANK_RECONCILIATION,
    BANK_STATEMENT,
    BANK_REC_CASH_ENTRY,
    BANK_REC_RECONCILIATION,
    BANK_CONNECTION,
    BANK_FEED_TRANSACTION,
    BANK_FEED_RULE,
    BANK_SYNC,
    BANK_RELATIONSHIP,
    BANK_QUALITY_METRIC,
    CURRENCY,
    EXCHANGE_RATE,
    STATEMENT_OF_AFFAIRS,
    CAPITAL_CALCULATION,
    SOX_CONTROL,
    SOX_CONTROL_TEST,
    SOX_DEFICIENCY,
    RISK_ITEM,
    AUDIT_ENGAGEMENT,
    CONTROL_ACCOUNT,
    RECEIPTS_PAYMENTS,
    SINGLE_ENTRY_CONVERSION,
    PROFIT_ESTIMATION,
    SALES_JOURNAL,
    PURCHASES_JOURNAL,
    CASH_RECEIPTS_JOURNAL,
    CASH_DISBURSEMENTS_JOURNAL,
    SALES_RETURNS_JOURNAL,
    PURCHASES_RETURNS_JOURNAL,
    VENDOR_BILL,
    EXPENSES_JOURNAL,
    ACCRUAL,
    PREPAYMENT,
    OPENING_BALANCE,
    BAD_DEBT,
    STOCK_ADJUSTMENT,
    INVENTORY_ITEM,
    INVENTORY_MOVEMENT,
    INVENTORY_ITEM_REVISION,
    YEAR_END_CLOSE,
    DOUBTFUL_DEBT_PROVISION_JOURNAL,
    LEDGER_ACCOUNT,
    JOURNAL_ENTRY,
    JOURNAL_SECURITY_EVIDENCE,
    PERIOD_SECURITY_EVIDENCE,
    RECONCILIATION_SECURITY_EVIDENCE,
    OFFLINE_CONFIRMATION,
    OFFLINE_CONFIRMATION_HEAD,
    OFFLINE_REPLICA_RECEIPT,
    DELEGATION_JOURNAL_CHALLENGE,
    DELEGATION_QUOTA_COUNTER,
    DELEGATION_USE_RECEIPT,
    OFFLINE_JOURNAL_PENDING,
    OFFLINE_JOURNAL_HEAD,
    OFFLINE_JOURNAL_CLOCK,
    JOURNAL_APPROVAL_CONSUMPTION,
    PROTECTED_WORKFLOW_INSTANCE,
    PROTECTED_WORKFLOW_VOTE,
    AUTHENTICATED_SESSION,
    SYNC_DEVICE,
    DEVICE_QUARANTINE_EVIDENCE,
    JOURNAL_DRAFT,
    CLOSED_PERIOD,
    BOOK_CURRENCY_CHANGE,
    BOOK_YEAR_CHANGE,
    BOOK_WORKING_DAYS,
    BOOK_TIME_ZONE,
    BOOK_PLACE,
    ACCOUNT_GROUP,
    ACCOUNT_IN_GROUP,
    BOOK_STANDARD,
    SALE_TERMS,
    ECONOMIC_EVENT,
    REPEATING_ENTRY,
    INVOICE,
    STANDARDS_CONFIG,
    ACCOUNT_MAPPING,
    ACCOUNTING_POLICY,
    COMPLIANCE_CHECK,
    DEPARTMENT,
    DEPARTMENT_ALLOCATION_RULE,
    DEPARTMENT_COST_POOL,
    DEPARTMENT_ALLOCATION,
    INTER_DEPARTMENT_BILL,
    DEPARTMENT_FINANCIALS,
    COMPANY,
    COMPANY_SHARE_CAPITAL,
    CAPITAL_TRANSACTION,
    DIVIDEND,
    DIVIDEND_PAYMENT,
    RETAINED_EARNINGS,
    COMPANY_RESERVE,
    CASH_BANK_ACCOUNT,
    CASH_ENTRY,
    CASH_RECONCILIATION,
    CASH_FLOW_ENTRY,
    IFRS_REPORT,
    DISCLOSURE_NOTE,
    INTERCOMPANY_ENTITY,
    INTERCOMPANY_TRANSACTION,
    INTERCOMPANY_ELIMINATION,
    CASH_FLOW_SUMMARY,
    BALANCE_SHEET,
    FUND,
    FUND_TRANSACTION,
    REVENUE_CONTRACT,
    CAPITAL_RECONSTRUCTION,
    RECONSTRUCTION_ADJUSTMENT,
    RESERVE_CONVERSION,
    DEBENTURE_CLASS,
    DEBENTURE_ISSUE,
    DEBENTURE_INTEREST,
    DEBENTURE_REDEMPTION,
    SHARE_ISSUE,
    SHAREHOLDER,
    INITIAL_INVESTMENT,
    SHARE_REDEMPTION,
    FRESH_ISSUE,
    CRR_REQUIREMENT,
    REDEMPTION_TRANSACTION,
    CRR_CREATION,
    CRR_UTILIZATION,
    SHARE_PREMIUM_ENTRY,
    PREMIUM_UTILIZATION,
    PREMIUM_ADJUSTMENT,
    PROFIT_APPROPRIATION,
    INTERIM_DIVIDEND,
    PRIOR_YEAR_ADJUSTMENT,
    GENERAL_RESERVE,
    RESERVE_ALLOCATION,
    RESERVE_UTILIZATION,
    BONUS_ISSUE,
    RIGHT_ISSUE,
    RENUNCIATION,
    ORDINARY_DIVIDEND,
    PREFERENCE_CLASS,
    PREFERENCE_DIVIDEND,
    PREFERENCE_REDEMPTION,
    SHARE_CLASS,
    SHARE_ISSUANCE,
    SHARE_BUYBACK,
    REVALUATION_ENTRY,
    REVALUATION_UTILIZATION,
    CUMULATIVE_REVALUATION,
    ASSET_SCHEDULE,
    TRADING_ACCOUNT_STATEMENT,
    PRODUCTION_COST_STATEMENT,
    NPO_SCALE_ORG,
    NPO_SCALE_BRANCH,
    NPO_SCALE_VENDOR,
    NPO_SCALE_PURCHASE,
    NPO_SCALE_REVENUE,
    NPO_SCALE_EXPENSE,
    NPO_SCALE_RECEIPT,
    NPO_SCALE_DONOR,
    NPO_SCALE_DONATION,
    NPO_SCALE_PLEDGE,
    NPO_SCALE_SHAREHOLDER,
    NPO_SCALE_DIRECTOR,
    NPO_SCALE_DIVIDEND,
    NPO_SCALE_PARTNER,
    NPO_SCALE_PARTNER_DRAW,
    NPO_SCALE_BUDGET,
    NPO_SCALE_COMPLIANCE,
    NPO_SCALE_BALANCE_ITEM,
    NPO_FUND,
    NPO_FUND_TRANSACTION,
    NPO_FUND_RESTRICTION,
    NPO_NET_ASSETS,
    NPO_DONATION,
    NPO_GRANT,
    NPO_GRANT_DRAWDOWN,
    NPO_PROJECT,
    NPO_PROGRAM,
    NPO_DONOR,
    NPO_BUDGET,
    NPO_BUDGET_LINE,
    NPO_INTERNAL_CONTROL,
    NPO_AUDIT_REPORT,
    NPO_PROGRAM_METRIC,
    NPO_IMPACT_MEASUREMENT,
    NPO_VOLUNTEER_RECORD,
    NPO_STATEMENT_OF_ACTIVITIES,
    NPO_STATEMENT_OF_POSITION,
    CREDITOR_TRANSACTION,
    EXPENSE,
    COMMUNITY_GROUP,
    GROUP_MEMBER,
    GROUP_CONTRIBUTION,
    GROUP_PAYOUT,
    PARTNERSHIP_AGREEMENT,
    PARTNER_CHANGE,
    DISSOLUTION_REPORT,
    PARTNERSHIP_REVALUATION,
    BAD_DEBT_RECORD,
    RECOVERY_JOURNAL,
    PROVISION_POLICY,
    DEBTOR_RECORD,
    PROVISION_JOURNAL,
    DOUBTFUL_DEBTOR,
    DOUBTFUL_PROVISION,
    DEBTOR_TRANSACTION,
    RECONCILIATION_ERROR,
    RECONCILIATION_REPORT,
    INTEGRITY_CHECK,
    FINANCIAL_DOCUMENT,
    ACTIVITY,
    ACTIVITY_BUDGET,
    SELLING_PRICE_ANALYSIS,
    REPORT_TEMPLATE,
    REPORT_SCHEDULE,
    GENERATED_REPORT,
    DISTRIBUTION_LIST,
    REPORT_SUBSCRIPTION,
    JOURNAL_LINE,
    JOURNAL_DRAFT_LINE,
    DISTRIBUTION_LOG,
];

/// What a dump holds, in the order it was taken.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dump {
    pub records: Vec<Entry>,
    pub edges: Vec<Edge>,
}

/// Every record kind that belongs to a crate above this one.
///
/// This crate cannot name their constants without depending on them, so the two words of each are written again here.
/// `tests/every_kind_is_carried.rs` reads the whole workspace and fails when one is missing or differs.
pub const KINDS_OF_OTHER_CRATES: &[RecordKind] = &[
    // apps/api-server's Book sharing, written through protected_book_sharing.rs
    RecordKind::new("SyncMembership", "OWNS_SYNC_MEMBERSHIP"),
    RecordKind::new("SyncMetadata", "OWNS_SYNC_METADATA"),
    RecordKind::new("SyncAudit", "OWNS_SYNC_AUDIT"),
    // apps/api-server/src/identity.rs
    RecordKind::new("RoleDef", "OWNS_ROLE"),
    RecordKind::new("AuditEntry", "OWNS_AUDIT_ENTRY"),
    RecordKind::new("PublicKey", "OWNS_PUBLIC_KEY"),
    // crates/domains/accounting/src/measures.rs
    RecordKind::new("BookMeasure", "OWNS_BOOK_MEASURE"),
    // crates/domains/analytics/src/benchmarking.rs
    RecordKind::new("BenchmarkMetric", "OWNS_METRIC"),
    RecordKind::new("BenchmarkResult", "OWNS_RESULT"),
    RecordKind::new("PeerComparison", "OWNS_PEER"),
    // crates/domains/audit/src/compliance.rs
    RecordKind::new("AuditEvent", "OWNS_EVENT"),
    RecordKind::new("VersionSnapshot", "OWNS_SNAPSHOT"),
    // crates/domains/automation/src/automations.rs
    RecordKind::new("AutomationRule", "OWNS_AUTOMATION_RULE"),
    RecordKind::new("WorkflowExecution", "OWNS_WORKFLOW_EXECUTION"),
    // crates/domains/compliance/src/privacy.rs
    RecordKind::new("PrivacyRequest", "OWNS_PRIVACY_REQUEST"),
    RecordKind::new("ConsentRecord", "OWNS_CONSENT"),
    // crates/domains/compliance/src/regulation.rs
    RecordKind::new("Regulation", "OWNS_REGULATION"),
    // crates/domains/data/src/backup.rs
    RecordKind::new("EncryptedBackup", "OWNS_ENCRYPTED_BACKUP"),
    RecordKind::new("EncryptedRestore", "OWNS_ENCRYPTED_RESTORE"),
    // crates/domains/data/src/pipelines.rs
    RecordKind::new("EtlPipeline", "OWNS_ETL_PIPELINE"),
    // crates/domains/data/src/warehouse.rs
    RecordKind::new("WarehouseDimension", "OWNS_DIMENSION"),
    RecordKind::new("WarehouseFact", "OWNS_FACT"),
    RecordKind::new("WarehouseQuery", "OWNS_QUERY"),
    RecordKind::new("WarehouseLoad", "OWNS_WAREHOUSE_LOAD"),
    // crates/domains/identity/src/kyc.rs
    RecordKind::new("FinancialProfile", "OWNS_PROFILE"),
    // crates/domains/invoicing/src/billing.rs
    RecordKind::new("Plan", "OWNS_PLAN"),
    RecordKind::new("Subscription", "OWNS_SUBSCRIPTION"),
    // crates/domains/invoicing/src/discounts.rs
    RecordKind::new("DiscountRule", "OWNS_DISCOUNT_RULE"),
    // crates/domains/invoicing/src/invoices.rs
    RecordKind::new("InvoiceCustomer", "OWNS_INVOICE_CUSTOMER"),
    RecordKind::new("InvoicePayment", "OWNS_INVOICE_PAYMENT"),
    // crates/domains/multimodal/src/capture.rs
    RecordKind::new("MultimodalCapture", "OWNS_MULTIMODAL_CAPTURE"),
    RecordKind::new("CaptureCorrection", "OWNS_CAPTURE_CORRECTION"),
    // crates/domains/payments/src/pos.rs
    RecordKind::new("PosDevice", "OWNS_POS_DEVICE"),
    RecordKind::new("PosTransaction", "OWNS_POS_TRANSACTION"),
    // crates/domains/payroll/src/benefits.rs
    RecordKind::new("BenefitPlan", "OWNS_BENEFIT_PLAN"),
    RecordKind::new("BenefitEnrollment", "OWNS_ENROLLMENT"),
    RecordKind::new("LeaveAccrual", "OWNS_LEAVE_ACCRUAL"),
    // crates/domains/workflow/src/orchestration.rs
    RecordKind::new("OrchestratedWorkflow", "OWNS_ORCHESTRATED_WORKFLOW"),
    // crates/domains/workflow/src/workflow.rs
    RecordKind::new("WorkflowDefinition", "OWNS_WORKFLOW_DEFINITION"),
    RecordKind::new("WorkflowInstance", "OWNS_WORKFLOW_INSTANCE"),
    // crates/platform/admin/src/admin.rs
    RecordKind::new("AdminFeatureOverride", "OWNS_FEATURE_OVERRIDE"),
    RecordKind::new("AdminOrgFeatureConfig", "OWNS_ORG_FEATURE"),
    RecordKind::new("AdminRolloutSchedule", "OWNS_ROLLOUT_SCHEDULE"),
    RecordKind::new("AdminFeatureRequest", "OWNS_FEATURE_REQUEST"),
    RecordKind::new("AdminConfigOverride", "OWNS_CONFIG_OVERRIDE"),
    RecordKind::new("AdminAuditEntry", "OWNS_ADMIN_AUDIT"),
    // crates/platform/alerts/src/alerts.rs
    RecordKind::new("AlertRule", "OWNS_ALERT_RULE"),
    RecordKind::new("AlertRecord", "OWNS_ALERT"),
    // crates/platform/cache/src/cache.rs
    RecordKind::new("CacheEntry", "OWNS_CACHE_ENTRY"),
    RecordKind::new("CacheCounter", "OWNS_CACHE_COUNTER"),
    // crates/platform/documents/src/documents.rs
    RecordKind::new("Document", "OWNS_DOCUMENT"),
    // crates/platform/events/src/events.rs
    RecordKind::new("BusEvent", "OWNS_BUS_EVENT"),
    RecordKind::new("BusSubscription", "OWNS_BUS_SUBSCRIPTION"),
    RecordKind::new("BusDelivery", "OWNS_BUS_DELIVERY"),
    // crates/platform/events/src/realtime.rs
    RecordKind::new("RealtimeDelivery", "OWNS_REALTIME_DELIVERY"),
    RecordKind::new("RealtimeBroadcast", "OWNS_REALTIME_BROADCAST"),
    // crates/platform/identity/src/mfa.rs
    RecordKind::new("MfaEnrolment", "OWNS_MFA_ENROLMENT"),
    RecordKind::new("MfaChallenge", "OWNS_MFA_CHALLENGE"),
    RecordKind::new("MfaAttempt", "OWNS_MFA_ATTEMPT"),
    // crates/platform/notifications/src/notifications.rs
    RecordKind::new("Notification", "OWNS_NOTIFICATION"),
    RecordKind::new("NotificationPreference", "OWNS_NOTIFICATION_PREFERENCE"),
    // crates/platform/offline-sync/src/conflict.rs
    RecordKind::new("SyncRecordVersion", "OWNS_SYNC_RECORD_VERSION"),
    // crates/platform/offline-sync/src/sync.rs
    RecordKind::new("SyncBook", "OWNS_SYNC_BOOK"),
    RecordKind::new("SyncEntry", "OWNS_SYNC_ENTRY"),
    // crates/platform/tenancy/src/organisation.rs
    RecordKind::new("Organization", "OWNS_ORGANIZATION"),
    RecordKind::new("OrganizationMembership", "OWNS_ORGANIZATION_MEMBERSHIP"),
    // crates/platform/webhooks/src/webhooks.rs
    RecordKind::new("WebhookEndpoint", "OWNS_WEBHOOK_ENDPOINT"),
    RecordKind::new("WebhookDelivery", "OWNS_WEBHOOK_DELIVERY"),
];

fn known(label: &str) -> Option<RecordKind> {
    KINDS
        .iter()
        .chain(KINDS_OF_OTHER_CRATES)
        .find(|kind| kind.label == label)
        .copied()
}

/// One stored record: its kind, and its properties exactly as the store held them.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub kind: String,
    pub record: Value,
}

/// One stored edge: what it joins, and what it is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub label: String,
    pub to: String,
}

/// How much a restore put back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Restored {
    pub records: usize,
    pub edges: usize,
}

impl Dump {
    /// Take everything the store holds, newest first within each kind.
    ///
    /// It is everything or a refusal. A kind this build does not know, or more records of one kind than
    /// `limit_per_kind`, stops the dump and says which: a dump that left something out would look complete.
    pub fn take<G: Graph + ?Sized>(graph: &G, limit_per_kind: usize) -> Result<Self, StoreError> {
        let mut records = Vec::new();
        for label in graph.kinds_held()? {
            let kind = &known(&label).ok_or_else(|| {
                StoreError::Invalid(format!(
                    "this store holds {label} records, which this build does not know, so it cannot move them. Use the \
                     build that wrote them. Nothing was changed."
                ))
            })?;
            // the store counts the kind first, and then all of it is read in one listing in the order it was written: a
            // listing capped at a limit could agree with another capped the same way while records lay beyond both
            let held = PlatformRecords::new(graph, *kind);
            let counted = held.count()?;
            let rows = held.list(counted.saturating_add(1))?;
            if rows.len() != counted {
                return Err(StoreError::Invalid(format!(
                    "the store counted {counted} {label} records and then listed {}, so it changed while it was read. \
                     Stop what writes to it and take the dump again. Nothing was changed.",
                    rows.len()
                )));
            }
            if rows.len() > limit_per_kind {
                return Err(StoreError::Invalid(format!(
                    "this store holds {} {label} records, more than {limit_per_kind}, so a dump of that many would \
                     leave some out. Nothing was changed.",
                    rows.len()
                )));
            }
            for mut record in rows {
                // a store written before people had a label of their own holds them as `Account`, with no Book
                let kind = &if is_person_under_old_label(&label, &record) {
                    PERSON
                } else {
                    *kind
                };
                if *kind == SYNC_DEVICE {
                    crate::sync_device::restored(&mut record)?;
                } else if *kind == AUTHENTICATED_SESSION {
                    let fields = record
                        .as_object_mut()
                        .ok_or_else(|| StoreError::Invalid("invalid session record".into()))?;
                    fields.insert("active".into(), json!(false));
                } else if [
                    PROTECTED_WORKFLOW_INSTANCE,
                    PROTECTED_WORKFLOW_VOTE,
                    OFFLINE_JOURNAL_PENDING,
                    OFFLINE_JOURNAL_HEAD,
                    OFFLINE_JOURNAL_CLOCK,
                    OFFLINE_CONFIRMATION,
                    OFFLINE_CONFIRMATION_HEAD,
                    OFFLINE_REPLICA_RECEIPT,
                    DELEGATION_JOURNAL_CHALLENGE,
                    DELEGATION_QUOTA_COUNTER,
                    DELEGATION_USE_RECEIPT,
                    RECONCILIATION_SECURITY_EVIDENCE,
                    DEVICE_QUARANTINE_EVIDENCE,
                ]
                .contains(kind)
                {
                    let fields = record.as_object_mut().ok_or_else(|| {
                        StoreError::Invalid("invalid protected workflow record".into())
                    })?;
                    fields.remove(crate::journal_review::VOTE_ADMISSION_FIELD);
                    fields.insert("restored".into(), json!(true));
                }
                records.push(Entry {
                    kind: kind.label.to_string(),
                    record,
                });
            }
        }
        let edges = graph
            .all_edges()?
            .into_iter()
            .map(|(from, label, to)| Edge { from, label, to })
            .collect();
        Ok(Self { records, edges })
    }

    /// Take every record and edge the store holds, however many there are.
    pub fn everything<G: Graph + ?Sized>(graph: &G) -> Result<Self, StoreError> {
        Self::take(graph, usize::MAX)
    }

    /// The dump as text, one JSON object per line.
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for entry in &self.records {
            text.push_str(&json!({"record": entry.kind, "fields": entry.record}).to_string());
            text.push('\n');
        }
        for edge in &self.edges {
            text.push_str(
                &json!({"edge": edge.label, "from": edge.from, "to": edge.to}).to_string(),
            );
            text.push('\n');
        }
        text
    }

    /// Read a dump back from text. Every line is checked, so a truncated or edited file is refused rather than half
    /// loaded.
    pub fn from_text(text: &str) -> Result<Self, StoreError> {
        let mut dump = Self::default();
        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let parsed: Value = serde_json::from_str(line)
                .map_err(|_| StoreError::Invalid(format!("line {} is not JSON", number + 1)))?;
            if let Some(kind) = parsed.get("record").and_then(Value::as_str) {
                let fields = parsed.get("fields").cloned().ok_or_else(|| {
                    StoreError::Invalid(format!(
                        "line {} names a record with no fields",
                        number + 1
                    ))
                })?;
                dump.records.push(Entry {
                    kind: kind.to_string(),
                    record: fields,
                });
            } else if let Some(label) = parsed.get("edge").and_then(Value::as_str) {
                let from = parsed.get("from").and_then(Value::as_str).ok_or_else(|| {
                    StoreError::Invalid(format!("line {} is an edge from nowhere", number + 1))
                })?;
                let to = parsed.get("to").and_then(Value::as_str).ok_or_else(|| {
                    StoreError::Invalid(format!("line {} is an edge to nowhere", number + 1))
                })?;
                dump.edges.push(Edge {
                    from: from.to_string(),
                    label: label.to_string(),
                    to: to.to_string(),
                });
            } else {
                return Err(StoreError::Invalid(format!(
                    "line {} is neither a record nor an edge",
                    number + 1
                )));
            }
        }
        Ok(dump)
    }

    /// Write the dump into a store, as it was.
    ///
    /// Records go in with their own ids and their own owners, because a restore is not a client creating something: it is
    /// the same rows arriving somewhere else. Edges follow, since an edge needs both ends to exist first.
    pub fn restore<G: Graph + ?Sized>(&self, graph: &G) -> Result<Restored, StoreError> {
        let records = self.restore_records(graph, 0, self.records.len())?;
        let edges = self.restore_edges(graph)?;
        Ok(Restored { records, edges })
    }

    /// Write records `from..until` of the restore order, oldest first, and answer how many were written.
    ///
    /// A restore that is cut off part way is taken up again from where it stopped: each record is written with its own id,
    /// so writing one a second time replaces it rather than adding another.
    pub fn restore_records<G: Graph + ?Sized>(
        &self,
        graph: &G,
        from: usize,
        until: usize,
    ) -> Result<usize, StoreError> {
        let mut restored = Restored::default();
        let until = until.min(self.records.len());
        // a dump lists the newest first and a store numbers what it is given in turn, so the oldest is written first
        for entry in self
            .records
            .iter()
            .rev()
            .skip(from)
            .take(until.saturating_sub(from))
        {
            let kind = &known(&entry.kind)
                .map(|kind| {
                    if is_person_under_old_label(&entry.kind, &entry.record) {
                        PERSON
                    } else {
                        kind
                    }
                })
                .ok_or_else(|| {
                    StoreError::Invalid(format!(
                        "this dump holds a {}, which this build does not know",
                        entry.kind
                    ))
                })?;
            if *kind == SYNC_DEVICE {
                let mut device = entry.record.clone();
                crate::sync_device::restored(&mut device)?;
                PlatformRecords::new(graph, *kind).reinstate(&device)?;
            } else if *kind == AUTHENTICATED_SESSION {
                let mut inactive = entry.record.clone();
                let fields = inactive
                    .as_object_mut()
                    .ok_or_else(|| StoreError::Invalid("invalid restored session record".into()))?;
                fields.insert("active".into(), json!(false));
                PlatformRecords::new(graph, *kind).reinstate(&inactive)?;
            } else if [
                PROTECTED_WORKFLOW_INSTANCE,
                PROTECTED_WORKFLOW_VOTE,
                OFFLINE_JOURNAL_PENDING,
                OFFLINE_JOURNAL_HEAD,
                OFFLINE_JOURNAL_CLOCK,
                OFFLINE_CONFIRMATION,
                OFFLINE_CONFIRMATION_HEAD,
                OFFLINE_REPLICA_RECEIPT,
                DELEGATION_JOURNAL_CHALLENGE,
                DELEGATION_QUOTA_COUNTER,
                DELEGATION_USE_RECEIPT,
                RECONCILIATION_SECURITY_EVIDENCE,
                DEVICE_QUARANTINE_EVIDENCE,
            ]
            .contains(kind)
            {
                let mut record = entry.record.clone();
                let fields = record.as_object_mut().ok_or_else(|| {
                    StoreError::Invalid("invalid restored workflow record".into())
                })?;
                fields.remove(crate::journal_review::VOTE_ADMISSION_FIELD);
                fields.insert("restored".into(), json!(true));
                PlatformRecords::new(graph, *kind).reinstate(&record)?;
            } else {
                PlatformRecords::new(graph, *kind).reinstate(&entry.record)?;
            }
            restored.records += 1;
        }
        Ok(restored.records)
    }

    /// Write every edge. An edge needs both ends, so this follows the records, and an edge already there stays one edge.
    pub fn restore_edges<G: Graph + ?Sized>(&self, graph: &G) -> Result<usize, StoreError> {
        for edge in &self.edges {
            graph.create_edge(&edge.from, &edge.label, &edge.to)?;
        }
        Ok(self.edges.len())
    }

    /// Compare two dumps as sets, so a restore can be checked against what it came from.
    ///
    /// Order is deliberately ignored: a store is free to hand records back in its own order, and a comparison that
    /// cared would fail for a reason that is not a data loss.
    pub fn differences(&self, other: &Self) -> Vec<String> {
        let mut found = Vec::new();
        let key = |entry: &Entry| {
            (
                entry.kind.clone(),
                entry
                    .record
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            )
        };
        let mine: std::collections::BTreeMap<_, _> =
            self.records.iter().map(|e| (key(e), e)).collect();
        let theirs: std::collections::BTreeMap<_, _> =
            other.records.iter().map(|e| (key(e), e)).collect();
        for (id, entry) in &mine {
            match theirs.get(id) {
                None => found.push(format!("{} {} did not arrive", entry.kind, id.1)),
                Some(arrived) if arrived.record != entry.record => {
                    found.push(format!("{} {} arrived changed", entry.kind, id.1))
                }
                Some(_) => {}
            }
        }
        for (id, entry) in &theirs {
            if !mine.contains_key(id) {
                found.push(format!("{} {} was not in the source", entry.kind, id.1));
            }
        }
        let mut left = self.edges.clone();
        let mut right = other.edges.clone();
        let order =
            |a: &Edge, b: &Edge| (&a.from, &a.label, &a.to).cmp(&(&b.from, &b.label, &b.to));
        left.sort_by(order);
        right.sort_by(order);
        if left != right {
            found.push(format!(
                "edges differ: {} left, {} arrived",
                left.len(),
                right.len()
            ));
        }
        found
    }
}

/// How many of one thing a dump holds, and the SHA-256 of them in the order of their ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence {
    pub count: usize,
    pub digest: String,
}

/// A dump counted and stamped, kind by kind, so two can be compared without comparing every record and a dump file can be
/// checked against what was taken before it is restored.
///
/// A digest covers each record's id and every field, written with the keys in order, so a record that arrives with one
/// figure changed gives another digest, and two stores that list the same records in another order give the same one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// The version of this layout. A manifest written by another version is read as that version or refused.
    pub format: u32,
    pub kinds: std::collections::BTreeMap<String, Evidence>,
    pub edges: Evidence,
}

/// JSON with every object's keys in order, so the same record always gives the same bytes.
fn canonical(value: &Value) -> String {
    match value {
        Value::Object(fields) => {
            let mut keys: Vec<&String> = fields.keys().collect();
            keys.sort();
            let inner: Vec<String> = keys
                .into_iter()
                .map(|key| format!("{}:{}", Value::String(key.clone()), canonical(&fields[key])))
                .collect();
            format!("{{{}}}", inner.join(","))
        }
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(canonical).collect::<Vec<_>>().join(",")
        ),
        other => other.to_string(),
    }
}

fn stamp(lines: &[String]) -> Evidence {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    Evidence {
        count: lines.len(),
        digest: vimbai_common::cryptography::hashing::sha256(text.as_bytes()).hex(),
    }
}

impl Dump {
    /// Count and stamp what this dump holds.
    pub fn manifest(&self) -> Manifest {
        let mut by_kind: std::collections::BTreeMap<String, Vec<(String, String)>> =
            std::collections::BTreeMap::new();
        for entry in &self.records {
            let id = entry
                .record
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            by_kind
                .entry(entry.kind.clone())
                .or_default()
                .push((id, canonical(&entry.record)));
        }
        let kinds = by_kind
            .into_iter()
            .map(|(kind, mut rows)| {
                rows.sort();
                let lines: Vec<String> = rows
                    .into_iter()
                    .map(|(id, record)| format!("{id}\t{record}"))
                    .collect();
                (kind, stamp(&lines))
            })
            .collect();
        let mut edges: Vec<String> = self
            .edges
            .iter()
            .map(|edge| format!("{}\t{}\t{}", edge.from, edge.label, edge.to))
            .collect();
        edges.sort();
        Manifest {
            format: 1,
            kinds,
            edges: stamp(&edges),
        }
    }
}

impl Manifest {
    /// One digest for the whole manifest, so a move can name the snapshot it is carrying in a single word.
    pub fn digest(&self) -> String {
        vimbai_common::cryptography::hashing::sha256(canonical(&self.to_json()).as_bytes()).hex()
    }

    pub fn records(&self) -> usize {
        self.kinds.values().map(|kind| kind.count).sum()
    }

    pub fn to_json(&self) -> Value {
        let kinds: serde_json::Map<String, Value> = self
            .kinds
            .iter()
            .map(|(kind, evidence)| {
                (
                    kind.clone(),
                    json!({"count": evidence.count, "digest": evidence.digest}),
                )
            })
            .collect();
        json!({
            "format": self.format,
            "kinds": kinds,
            "edges": {"count": self.edges.count, "digest": self.edges.digest},
        })
    }

    /// Read a manifest written by `to_json`. Another format, or a field missing, is refused rather than guessed at.
    pub fn from_json(value: &Value) -> Result<Self, StoreError> {
        let refused = |what: &str| StoreError::Invalid(format!("the manifest {what}"));
        let format = value
            .get("format")
            .and_then(Value::as_u64)
            .ok_or_else(|| refused("has no format"))?;
        if format != 1 {
            return Err(refused(&format!(
                "is format {format}, which this build does not read"
            )));
        }
        let evidence = |value: &Value| -> Result<Evidence, StoreError> {
            Ok(Evidence {
                count: value
                    .get("count")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| refused("has a count missing"))? as usize,
                digest: value
                    .get("digest")
                    .and_then(Value::as_str)
                    .ok_or_else(|| refused("has a digest missing"))?
                    .to_string(),
            })
        };
        let mut kinds = std::collections::BTreeMap::new();
        for (kind, held) in value
            .get("kinds")
            .and_then(Value::as_object)
            .ok_or_else(|| refused("lists no kinds"))?
        {
            kinds.insert(kind.clone(), evidence(held)?);
        }
        Ok(Self {
            format: 1,
            kinds,
            edges: evidence(value.get("edges").ok_or_else(|| refused("has no edges"))?)?,
        })
    }

    /// What differs between two manifests, kind by kind, in words an operator can act on. Empty when they agree.
    pub fn differences(&self, arrived: &Self) -> Vec<String> {
        let mut found = Vec::new();
        let names: std::collections::BTreeSet<&String> =
            self.kinds.keys().chain(arrived.kinds.keys()).collect();
        for kind in names {
            match (self.kinds.get(kind), arrived.kinds.get(kind)) {
                (Some(left), Some(right)) if left.count != right.count => found.push(format!(
                    "{kind}: {} in the source, {} arrived",
                    left.count, right.count
                )),
                (Some(left), Some(right)) if left.digest != right.digest => found.push(format!(
                    "{kind}: the same {} records, but their contents differ",
                    left.count
                )),
                (Some(left), None) => found.push(format!(
                    "{kind}: {} in the source, none arrived",
                    left.count
                )),
                (None, Some(right)) => found.push(format!(
                    "{kind}: none in the source, {} arrived",
                    right.count
                )),
                _ => {}
            }
        }
        if self.edges.count != arrived.edges.count {
            found.push(format!(
                "edges: {} in the source, {} arrived",
                self.edges.count, arrived.edges.count
            ));
        } else if self.edges.digest != arrived.edges.digest {
            found.push(format!(
                "edges: the same {}, but they join other records",
                self.edges.count
            ));
        }
        found
    }
}
