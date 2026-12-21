<!-- Project request; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/initiation/project_request.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Create one scoped request under original input and evidence key without claiming registration/approval already occurred. Design-only at the pinned repository revision. The pinned owner design declares `src/initiation/project_request.rs` at line 715.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

A recorded initiation request is only a scoped draft; approval and resource assignment are independent evidence. Create one scoped request under original input and evidence key without claiming registration/approval already occurred. Accept the applicable `ProposalId, CharterRevision, SponsorRef, DecisionRef, ScopeKey` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Approved charter inputs and authorized sponsor decision
   ↓
Project request
   ↓
Proposed or registered project state
~~~

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `MissingSponsor, StaleDecision or CharterIncomplete` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ProposalId, CharterRevision, SponsorRef, DecisionRef, ScopeKey` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

**Proposed; NotRun.** Archived integration scenario: Initiation  /  NotRun. Approval for charter revision 3 excludes revision 4 with changed scope. Reject registration on the stale approval; a valid new approval registers one project even after replay. Isolated module check: Capture draft request Q referencing charter revision R1; present unrelated approved charter R0. Keep Q pending without creating an approved project or reserved capacity.
