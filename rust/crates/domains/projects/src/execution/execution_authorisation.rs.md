# Ownership

This file owns the planned `src/execution/execution_authorisation.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Validate work scope, timing, latest authority and safety/quality prerequisites before release; flags never create authority.

Design-only at the pinned repository revision.

Exact owning design pin: [rust/crates/domains/projects/PROJECTS-DESIGN.md:1534](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/projects/PROJECTS-DESIGN.md#L1534).

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Validate work scope, timing, latest authority and safety/quality prerequisites before release; flags never create authority. Accept the applicable `ReleaseId, ActivityRevision, OperationId, EvidenceRef, ApprovedExtent` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

**File-specific invariant:** An ordinary office renovation administrative work-review document pointer references exact project report edition and independent outcome; cannot issue work approval, perform execution or control equipment.

# Integration

```text
Authorized release, site facts and acceptance evidence
   ↓
Projects execution/execution_authorisation
   ↓
Scoped accepted work or unresolved effect
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `NotReleased, StaleAuthority or EvidenceUnverified` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `ReleaseId, ActivityRevision, OperationId, EvidenceRef, ApprovedExtent` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

Use [PRJ112-09](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-09) and focused positive/negative tests of the specific file rule: Validate work scope, timing, latest authority and safety/quality prerequisites before release; flags never create authority. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.

**File-specific proposed acceptance (NotRun):** Fixture office decoration request W@1 reviewed, W@2 amended without matching external review. Reader keeps W@1 history and W@2 unresolved, no execution.

Original acceptance trace: `rust/crates/domains/projects/PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-09`. This is design qualification only; execution and owner acceptance remain NotRun.
