# Ownership

This file owns the automation / triggers module surface contract for Reporting `automation/triggers`. The planned target `src/automation/triggers/mod.rs` appears in the [pinned master](../../../REPORTING-DESIGN.md) at source line 1825.

Exact repository placement verified against [pinned master](../../../REPORTING-DESIGN.md) line 1825 for `rust/crates/domains/reporting/src/automation/triggers/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Expose only declared child interfaces: `conditional_trigger.rs`, `event_trigger.rs`, `manual_trigger.rs`, `period_trigger.rs`, `scheduled_trigger.rs`, `threshold_trigger.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: Trigger catalogue exposes source-event and schedule descriptor metadata by original ID; reading does not subscribe, schedule or dispatch. Exact local direct children: scheduled_trigger.rs, event_trigger.rs, threshold_trigger.rs, manual_trigger.rs, period_trigger.rs, conditional_trigger.rs.

Exact direct planned child contracts: `conditional_trigger.rs.md`, `event_trigger.rs.md`, `manual_trigger.rs.md`, `period_trigger.rs.md`, `scheduled_trigger.rs.md`, `threshold_trigger.rs.md`.

# Integration

```text
approved report edition and current scoped recipients
   ↓
automation / triggers module surface
   ↓
qualified delivery handoff and status review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible automation / triggers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two mock trigger rows share label, one has event reference and the other an unresolved schedule record; reader lists both and neither initiates work.

Case trace: [h](../../../REPORTING-ACCEPTANCE-155.md#h).

Apply [H](../../../REPORTING-ACCEPTANCE-155.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
