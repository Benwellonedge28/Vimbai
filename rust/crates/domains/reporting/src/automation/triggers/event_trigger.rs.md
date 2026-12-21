# Ownership

This file owns the event trigger contract for Reporting `automation/triggers`. The planned target `src/automation/triggers/event_trigger.rs` appears in the [pinned master](../../../REPORTING-DESIGN.md) at source line 1827.

Exact repository placement verified against [pinned master](../../../REPORTING-DESIGN.md) line 1827 for `rust/crates/domains/reporting/src/automation/triggers/event_trigger.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Validate event trigger against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

Reconciliation rule: Event trigger description binds source event reference and report configuration edition without subscription or automatic scheduling.

# Integration

```text
approved report edition and current scoped recipients
   ↓
event trigger
   ↓
qualified delivery handoff and status review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible event trigger work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic trigger descriptors share category label but one references source event E1 and other E2; preserve separate descriptors without contacting source or starting generation.

Case trace: [h](../../../REPORTING-ACCEPTANCE-155.md#h).

Apply [H](../../../REPORTING-ACCEPTANCE-155.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
