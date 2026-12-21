# Ownership

This file owns the planned `src/foundation/ports/authority.rs` responsibility in the [Projects design](../../../PROJECTS-DESIGN.md). Consume existing scoped permission and fresh approval results. Signal unavailable or stale evidence and do not silently grant.

Design-only at the pinned repository revision.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:564](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L564).

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Consume existing scoped permission and fresh approval results. Signal unavailable or stale evidence and do not silently grant. Accept the applicable `ProjectId, BookScope, OperationId, ExpectedRevision, EvidenceRef` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

**File-specific invariant:** An ordinary office project review-record port consumes only externally issued administrative decision-reference metadata and exact scope/edition, never creates or evaluates grants.

# Integration

```text
Authorized project/Book context and owner ports
   ↓
Projects foundation/ports/authority
   ↓
Qualified project command/read result
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `ScopeMismatch, RevisionConflict or UnknownOutcome` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ProjectId, BookScope, OperationId, ExpectedRevision, EvidenceRef` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

Use [PRJ112-01](../../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-01) and focused positive/negative tests of the specific file rule: Consume existing scoped permission and fresh approval results. Signal unavailable or stale evidence and do not silently grant. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** Synthetic project P@1 has review D, P@2 amended no matching review. Reader returns P@2 unresolved, no permissions or write.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-01`. This is design qualification only; execution and owner acceptance remain NotRun.
