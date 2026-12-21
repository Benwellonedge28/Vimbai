# Ownership

This file owns the proposed `scheduling::mod` maintenance boundary, with implementation planned at `src/scheduling/mod.rs`.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1308; design only, not implementation or execution evidence.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose plans and confirmed schedule bindings, not physical work or availability control. Use explicit proposal, confirmed reservation, authorized work and execution states.

Reconciliation rule: Schedule records preserve requested date and externally observed work outcome separately. Exact direct child contracts: `capacity_constraints.rs`, `conflicting_work.rs`, `dependency_resolution.rs`, `due_assessment.rs`, `maintenance_window.rs`, `operating_calendar_reference.rs`, `overdue_work.rs`, `priority_resolution.rs`, `rescheduling.rs`, `resource_calendar_reference.rs`, `schedule_confirmation.rs`, `schedule_proposal.rs`, `schedule_revision.rs`, `scheduling_requirement.rs`, `verification.rs`.

# Integration

```text
verified Maintenance need and provider availability
   ↓
scheduling::mod
   ↓
Maintenance approved scheduling or work-order interface
```

Resolve exact Book/object scope, operative evidence and reviewed edition before publishing or changing state.

# Scalability

No semantic limit is imposed on eligible maintenance objects or evidence. Admit bounded operations, stream/paginate stable results and preserve resumable progress; never equate partial processing with full coverage.

# Determinism

Pin calendar, governing rules, observed source and scope editions. Tie-break using stable IDs or committed sequence rather than arrival or wall-clock timing. Preserve original intent identity on retry.

# Resource safety

Use safe Rust. Bound temporary resources, release admission on cancellation, and retain needed original evidence identifiers. Do not hold a transaction across independent owner calls or expose protected contents in diagnostics.

# Errors

Distinguish CapacityConflict / OutcomeUnknown. Treat absent, rejected and unknown outcomes distinctly; recover indeterminate writes by original identity.

# Serialization

Use versioned typed form with `operation_id, work_scope, revision, interval, reservation_ref`. Preserve exact numeric unit and presence, immutable revision and verification state; reject unsupported controlling values before mutation.

# Testing

File-specific proposed acceptance (NotRun): Window W1 reserved and W2 reported completed; W1 remains reserved with no completion.

See [S05](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s05). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
