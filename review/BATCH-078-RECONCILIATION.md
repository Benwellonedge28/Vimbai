# Batch 078 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/crates/calculations/CALCULATIONS-DESIGN.md](../rust/crates/calculations/CALCULATIONS-DESIGN.md) | Deterministic calculation | Reduce immutable exact inputs only; blocked currency conversion does not erase native balances. |
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Cash actuals and comparison | Cash movements contribute only on qualified committed evidence; planned amounts never post. |
| [rust/crates/domains/banking/BANKING-DESIGN.md](../rust/crates/domains/banking/BANKING-DESIGN.md) | Cash actuals and comparison | Observed and cleared external activity cannot establish posted cash alone. |
| [rust/crates/domains/budgeting/BUDGETING-DESIGN.md](../rust/crates/domains/budgeting/BUDGETING-DESIGN.md) | Scenario versions | Budgeting owns immutable proposed cash input revisions; existing mutable rolling forecast remains separate. |
| [rust/crates/domains/budgeting/docs/MASTER-BUDGETING.md](../rust/crates/domains/budgeting/docs/MASTER-BUDGETING.md) | Scenario versions | Do not promote or rewrite a baseline implicitly when publishing a scenario. |
| [rust/crates/domains/finance/FINANCE-DESIGN.md](../rust/crates/domains/finance/FINANCE-DESIGN.md) | Realization and cutover | Later observation can inform comparison or a future revision only; Finance is advisory. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Report and export | Report evidence class and scope with every displayed or exported cash value. |
| [rust/crates/domains/treasury/TREASURY-DESIGN.md](../rust/crates/domains/treasury/TREASURY-DESIGN.md) | Deterministic calculation | Keep Treasury positions, independently posted actuals and scenario cash distinct. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Cash actuals and comparison | The actuals cut requires full cash leg coverage at a pinned watermark. |
| [rust/crates/platform/books/BOOKS-DESIGN.md](../rust/crates/platform/books/BOOKS-DESIGN.md) | Report and export | Apply Book scope on every read, comparison or export; forecasting does not alter the ledger. |
| [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md](../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) | Report and export | Offline forecast drafts cannot overwrite or become authoritative by sync acknowledgement. |
