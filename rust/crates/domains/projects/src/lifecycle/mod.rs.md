# Ownership

This file owns the planned `src/lifecycle/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Expose staged lifecycle with preserved evidence and no scheduler auto-advancement into approved state.

Design-only at the pinned repository revision.

Exact owner placement: `src/lifecycle/mod.rs`, pinned master line 2400.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Expose staged lifecycle with preserved evidence and no scheduler auto-advancement into approved state. Accept the applicable `ProjectId, ExpectedHead, LifecycleState, EffectiveDate, ProofRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Preserve past qualified transition and current provisional successor in distinct revisions.

# Integration

```text
Authorized lifecycle command and current state
   ↓
Projects lifecycle/mod
   ↓
Verified transition or blocked stage
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `StaleHead, InvalidTransition or ApprovalUnresolved` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ProjectId, ExpectedHead, LifecycleState, EffectiveDate, ProofRef` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

File-specific proposed acceptance (NotRun): P accepted planning transition R1, then receives draft R2. Read both without rewriting R1 or treating R2 as operative.

Original acceptance context: Use [PRJ112-03](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-03) and focused positive/negative tests of the specific file rule: Expose staged lifecycle with preserved evidence and no scheduler auto-advancement into approved state. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.
