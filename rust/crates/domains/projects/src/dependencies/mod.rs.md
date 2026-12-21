# Ownership

This file owns the planned `src/dependencies/mod.rs` responsibility in the [Projects design](../../PROJECTS-DESIGN.md). Expose validated Project dependency semantics; pure calendar and graph algorithms remain reusable outside domain facts.

Design-only at the pinned repository revision.

Exact owner placement: `src/dependencies/mod.rs`, pinned master line 1023.

# Does not own

This file does not own financial meaning, cost calculation, procurement execution, contract amendment, user authorization, payroll, payment or journal posting. Keep existing domain ownership and qualify imported evidence.

# Invariants

Expose validated Project dependency semantics; pure calendar and graph algorithms remain reusable outside domain facts. Accept the applicable `DependencyId, FromId, ToId, RelationKind, CalendarRef, Lag` only under current authorized Book/project scope. Preserve stable source IDs and expected revision, treat missing evidence as pending, and record original outcome identity on any state-changing path. Operational status does not certify financial treatment.

Preserve dependency type and direction even when title or dates coincide.

# Integration

```text
Versioned relationship graph and calendar
   ↓
Projects dependencies/mod
   ↓
Qualified graph or schedule constraint
```

Delegate storage and native orchestration to their owners. An accepted Project fact may become input to a qualified financial decision; Projects never posts that decision just by returning a status.

# Scalability

No semantic limit is imposed on projects, work packages or historical scope. Page or stream stable graph/evidence inputs under configured workload budgets. Incomplete or truncated work does not prove complete coverage.

# Determinism

Use pinned revisions, exact units, declared calendars and explicit stable tie-breaks. Preserve accepted history when candidate plans are recalculated; observed time and effective business time are separately supplied.

# Resource safety

Use safe Rust and bounded iteration and allocations. Preserve cancel/retry checkpoints and use original operation identity to resolve unknown effects; avoid any unscoped queries or background authorization.

# Errors

Distinguish `MissingEndpoint, Cycle or UnauthorizedCrossProject` and InvalidInput. Reject unsupported modes and unauthorized scopes before mutation. When a state change could have applied, do not send a second operation under a new ID.

# Serialization

Version relevant `DependencyId, FromId, ToId, RelationKind, CalendarRef, Lag` with Common exact quantity/date/money, scoped typed IDs and explicit observation/acceptance states. Keep absent, explicit null and zero separate. Do not serialize external secrets or emit sensitive evidence beyond authorized references.

# Testing

File-specific proposed acceptance (NotRun): A depends on B, and both have same title. Ensure stable A→B edge and flag reverse proposal as cyclic rather than overwriting original.

Original acceptance context: Use [PRJ112-07](../../PROJECTS-DELIVERY-ACCEPTANCE-112.md#prj112-07) and focused positive/negative tests of the specific file rule: Expose validated Project dependency semantics; pure calendar and graph algorithms remain reusable outside domain facts. Assert exact references, revisions, outcome stages and absence of unauthorized financial effects. New behavior is NotRun.
