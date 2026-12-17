# Batch 082 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/apps/api-server/docs/documents/organisational/HOUSEHOLD_DOCUMENTS.md](../rust/apps/api-server/docs/documents/organisational/HOUSEHOLD_DOCUMENTS.md) | Access, offline and portability | Design archive companion: purpose-limited merchant and transfer proof with no fallback to private original. |
| [rust/crates/calculations/CALCULATIONS-DESIGN.md](../rust/crates/calculations/CALCULATIONS-DESIGN.md) | Shared cost and consent | Exact frozen shares sum to recognized merchant cost; payer self-share does not create a settlement. |
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Non-custodial application | No Household general-ledger or personal account effect in the initial management-only profile. |
| [rust/crates/domains/audit/AUDIT-DESIGN.md](../rust/crates/domains/audit/AUDIT-DESIGN.md) | Evidence-cut views and compatibility | Keep archival terms and receipt evidence without exposing another member’s private records. |
| [rust/crates/domains/banking/BANKING-DESIGN.md](../rust/crates/domains/banking/BANKING-DESIGN.md) | Personal funding and proofs | Personal funding and transfers are observed evidence, never Household cash mutations. |
| [rust/crates/domains/payments/PAYMENTS-DESIGN.md](../rust/crates/domains/payments/PAYMENTS-DESIGN.md) | Non-custodial application | Shared-cost applications are inert durable register entries and never initiate transfers. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Evidence-cut views and compatibility | Total cost, member settlement and outstanding balances use separate indicators and same-cut evidence. |
| [rust/crates/platform/books/BOOKS-DESIGN.md](../rust/crates/platform/books/BOOKS-DESIGN.md) | Shared cost and consent | Household profile scopes a consented shared-cost register without changing general Book or ledger authorities. |
| [rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md](../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) | Personal funding and proofs | Keep personal merchant or bank evidence in original custody and disclose only purpose-approved derivatives. |
| [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md](../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) | Access, offline and portability | Draft copies and transport acknowledgement do not authorize immutable allocation. |
