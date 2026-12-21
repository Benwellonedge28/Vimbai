# Ownership

This file owns the automation / execution module surface contract for Reporting `automation/execution`. The planned target `src/automation/execution/mod.rs` appears in the [pinned master](../../../REPORTING-DESIGN.md) at source line 1834.

Exact repository placement verified against [pinned master](../../../REPORTING-DESIGN.md) line 1834 for `rust/crates/domains/reporting/src/automation/execution/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics.

# Invariants

A recipient list or scheduling success is not proof of dispatch, acceptance or delivery. Recheck audience before effect. Use a stable operation and occurrence ID; uncertain outcomes resolve before retries. No real communication is performed by the package. Expose only declared child interfaces: `automation_request.rs`, `automation_run.rs`, `distribution_binding.rs`, `execution_receipt.rs`, `generation_binding.rs`, `publication_binding.rs`, `run_identity.rs`. Import does not render, publish, transmit or grant access.

Reconciliation rule: Execution record facade preserves requested edition, supplied run status and observed artifact references independently, without running an automation. Exact local direct children: automation_request.rs, automation_run.rs, run_identity.rs, generation_binding.rs, publication_binding.rs, distribution_binding.rs, execution_receipt.rs.

Exact direct planned child contracts: `automation_request.rs.md`, `automation_run.rs.md`, `distribution_binding.rs.md`, `execution_receipt.rs.md`, `generation_binding.rs.md`, `publication_binding.rs.md`, `run_identity.rs.md`.

# Integration

```text
approved report edition and current scoped recipients
   ↓
automation / execution module surface
   ↓
qualified delivery handoff and status review
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible automation / execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityRevoked`, `OutcomeUnknown`, `ReceiptMissing`, `ScheduleConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `OperationId`, `RecipientRef`, `Channel`, `PolicyEdition`, `ProviderReceipt`, `Outcome`, `ScheduleOccurrence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture two automation requests share label but are linked to different historical run IDs and artifact coverage; reader returns distinct states and does not invoke a report job.

Case trace: [h](../../../REPORTING-ACCEPTANCE-155.md#h).

Apply [H](../../../REPORTING-ACCEPTANCE-155.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
