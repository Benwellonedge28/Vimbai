<!-- Privacy / retention reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the retention reference contract for Automation `privacy`. The planned target `src/privacy/retention_reference.rs` appears in the [pinned master](../../AUTOMATION-DESIGN.md) at source line 2316.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects. No protected effect is executed here.

# Invariants

Exact scoped payload, current grant and current approved human decision required for protected effects. No implicit delegation from schedule, notification or runtime. A dry-run or planned communication sends nothing. Denial does not leak actor/record existence. Record exact meaning and original owner of retention reference; plans, delivery acknowledgments and durable owner results are not interchangeable. This is inert administrative evidence or status only. No action runs, no work is enqueued, and no protected outcome is inferred.

# Integration

~~~text
current owned permission and human decision evidence
   ↓
Privacy / retention reference
   ↓
reviewed scoped action admission
~~~

# Scalability

No semantic limit is imposed on eligible retention reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalExpired`, `ScopeDenied`, `PayloadChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ApprovalId`, `Scope`, `IntentRevision`, `ActorRef`, `PolicyEdition`, `Expiry`, `ReviewReceipt`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/privacy/retention_reference.rs, use an isolated fixture for this contract: Record exact meaning and original owner of retention reference; plans, delivery acknowledgments and durable owner results are not interchangeable. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
