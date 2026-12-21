<!-- Projects transition requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/lifecycle/transition_requirement.rs` responsibility in the Projects design. List required acceptance facts and disclose Missing or NotApplicable distinctly; never infer complete from absence of blockers. Design-only at the pinned repository revision.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence; no external dispatch, physical control, or financial effect.

# Invariants

List required acceptance facts and disclose Missing or NotApplicable distinctly; never infer complete from absence of blockers. Accept the applicable `ProjectId, ExpectedHead, LifecycleState, EffectiveDate, ProofRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Authorized lifecycle command and current state
   ↓
Projects transition requirement contract
   ↓
Verified transition or blocked stage
~~~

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

**Proposed; NotRun.** **Lifecycle / NotRun.** Suspend after accepted progress. Retain observed progress, block new work release and require current authority and prerequisites before resumption; a stale approved resume must not override cancel. Verify the transition requirement result tracks its own scoped evidence; an unavailable owner result stays unresolved.
