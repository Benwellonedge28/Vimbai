# Batch 080 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Period cutoff and estimation | Bind cutoff and estimate precision to approved service coverage, period and same-cut evidence; preserve original estimate and existing prepayment paths. |
| [rust/crates/domains/audit/AUDIT-DESIGN.md](../rust/crates/domains/audit/AUDIT-DESIGN.md) | Read snapshots and interim states | Retain immutable lineage and do not disclose surrounding commercial evidence unnecessarily. |
| [rust/crates/domains/automation/AUTOMATION-DESIGN.md](../rust/crates/domains/automation/AUTOMATION-DESIGN.md) | Exact protected contra and recovery | A scheduled reversal is an intent only, never evidence of posted financial effects. |
| [rust/crates/domains/payables/PAYABLES-DESIGN.md](../rust/crates/domains/payables/PAYABLES-DESIGN.md) | Bill identity and coverage | Retain supplier bill identity and qualify matching service coverage independently of estimation. |
| [rust/crates/domains/payments/PAYMENTS-DESIGN.md](../rust/crates/domains/payments/PAYMENTS-DESIGN.md) | Bill identity and coverage | Accrual, reversal and payable issuance do not initiate or establish payment. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Read snapshots and interim states | Separate interim actual movement from expected result and pin the period and journal cut. |
| [rust/crates/domains/taxation/TAXATION-DESIGN.md](../rust/crates/domains/taxation/TAXATION-DESIGN.md) | Period cutoff and estimation | Do not infer document tax eligibility from accrual estimate; the synthetic same-currency initial example is tax-free. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Exact protected contra and recovery | Bind exact contra to original journal evidence and reconcile original operation on unknown result. |
| [rust/crates/platform/books/BOOKS-DESIGN.md](../rust/crates/platform/books/BOOKS-DESIGN.md) | Compatibility and migration | Attribute accrual receipts, service coverage, supplier and legacy mapping to same paying Book without rewriting archive. |
| [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md](../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) | Compatibility and migration | An offline accrual or reversal intent is not authorization or durable financial state. |
