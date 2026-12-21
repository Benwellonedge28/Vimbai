<!-- Projects verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/changes/verification.rs` responsibility in the Projects design. Compare applied revision and original approval including external acknowledgments; uncertain apply requires lookup, not a fresh change request. Design-only at the pinned repository revision.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Compare applied revision and original approval including external acknowledgments; uncertain apply requires lookup, not a fresh change request. Accept the applicable `ChangeId, BaseRevision, ImpactCut, ProposedRevision, ApprovalRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

# Integration

~~~text
Candidate change with cross-owner impacts
   ↓
Projects verification contract
   ↓
Staged change or verified authorized apply
~~~

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `ImpactUnverified, StaleApproval or UnknownOutcome` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ChangeId, BaseRevision, ImpactCut, ProposedRevision, ApprovalRef` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

**Proposed; NotRun.** **Changes / NotRun.** An approved change for baseline A conflicts after independently approved baseline B becomes active. Never apply it by rebuilding against B silently. Retain both versions and requalify the dependent schedule and cost evidence. Verify the verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
