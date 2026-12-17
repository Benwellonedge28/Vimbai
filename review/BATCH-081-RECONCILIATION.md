# Batch 081 existing design reconciliation

Prior content and past clarifications retained in full. These notes specify safe boundaries for the first implementation handoff, not code or confirmed runtime support.

| Master candidate | Area | Clarification |
|---|---|---|
| [rust/crates/calculations/CALCULATIONS-DESIGN.md](../rust/crates/calculations/CALCULATIONS-DESIGN.md) | Exact schedule and revisions | Allocate exact minor units with pinned deterministic earliest-period remainder in the synthetic USD profile. |
| [rust/crates/domains/accounting/ACCOUNTING-DESIGN.md](../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) | Funding proof | Bind prepaid schedule to an independently qualified funding journal; do not credit cash again. |
| [rust/crates/domains/audit/AUDIT-DESIGN.md](../rust/crates/domains/audit/AUDIT-DESIGN.md) | Evidence reports and legacy cutover | Preserve legacy source bytes and release lineage; metadata repair cannot create a journal. |
| [rust/crates/domains/automation/AUTOMATION-DESIGN.md](../rust/crates/domains/automation/AUTOMATION-DESIGN.md) | Exact schedule and revisions | Scheduling and stopping proposals do not recognize expense, refunds or losses. |
| [rust/crates/domains/banking/BANKING-DESIGN.md](../rust/crates/domains/banking/BANKING-DESIGN.md) | Funding proof | Bank observation, funding and refund application have separate typed receipts. |
| [rust/crates/domains/payables/PAYABLES-DESIGN.md](../rust/crates/domains/payables/PAYABLES-DESIGN.md) | Contract cancellation and disposition | Contract termination or vendor promise alone does not create a journal or settlement. |
| [rust/crates/domains/payments/PAYMENTS-DESIGN.md](../rust/crates/domains/payments/PAYMENTS-DESIGN.md) | Contract cancellation and disposition | Confirm independently posted inbound application without issuing a transfer or duplicating cash. |
| [rust/crates/domains/reporting/REPORTING-DESIGN.md](../rust/crates/domains/reporting/REPORTING-DESIGN.md) | Evidence reports and legacy cutover | Report scheduled remaining and same-cut posted carrying value as separate evidence classes. |
| [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md](../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) | Protected recognition and recovery | Qualify release once per slice and resolve unknown outcomes by original operation identity. |
| [rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md](../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) | Protected recognition and recovery | Offline schedule intentions remain provisional and must revalidate evidence and open period online. |
