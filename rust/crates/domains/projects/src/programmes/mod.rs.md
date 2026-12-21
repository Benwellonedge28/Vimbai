# Ownership

This file owns the proposed `programmes::mod` contract within Projects: Expose a programme as a coordination layer, not authority over underlying project records.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2232; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Expose a programme as a coordination layer, not authority over underlying project records. For this family, linked project states remain governed by project owners. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Programme record retains exact constituent project ids and recorded relationship edition. Exact direct child contracts: `programme.rs`, `programme_benefit.rs`, `programme_budget_reference.rs`, `programme_change.rs`, `programme_charter.rs`, `programme_closure.rs`, `programme_dependency.rs`, `programme_governance.rs`, `programme_handover.rs`, `programme_objective.rs`, `programme_progress.rs`, `programme_register.rs`, `programme_resource_requirement.rs`, `programme_risk_reference.rs`, `programme_roadmap.rs`, `programme_schedule.rs`, `project_membership.rs`.

# Integration

```text
authorized programme charter and scoped project references
   ↓
programmes::mod
   ↓
programme coordination and reporting
```

Proposed input: `ProgrammeRevisionInput`; result: `ProgrammeOutcome`. Resolve current scoped authority and applicability before mutation, publication or exchange.

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including WrongScope / IncompleteMembers. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: programme_id, edition, membership_intervals, source_cuts. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

File-specific proposed acceptance (NotRun): Projects A and B have similar names but distinct IDs; both link separately.

Acceptance [M08](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m08) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
