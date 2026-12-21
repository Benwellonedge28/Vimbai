# Ownership

This file owns the proposed `work_orders::mod` maintenance boundary, with implementation planned at `src/work_orders/mod.rs`.

Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 1366; no source implementation or execution is asserted.

# Does not own

This file does not own equipment control, physical work procedures, stock custody, personnel authority, costing arithmetic, settlement, or ledger posting. Use qualified owner evidence for independently governed effects.

# Invariants

Expose immutable work-order revisions and distinct proposed, authorized, performed, accepted and closed stages. Use explicit proposal, confirmed reservation, authorized work and execution states.

Compose work_order_identity, work_order_revision, work_scope and work_order_creation without using an unaccepted proposal as an accepted order revision. Planned direct child contracts: `dependencies`, `equipment_reference`, `estimated_duration`, `maintenance_plan_reference`, `maintenance_request_reference`, `priority`, `required_completion`, `task_assignment`, `verification`, `work_order`, `work_order_assignment`, `work_order_cancellation`, `work_order_closure`, `work_order_completion`, `work_order_creation`, `work_order_identity`, `work_order_release`, `work_order_revision`, `work_order_suspension`, `work_order_type`, `work_scope`.

# Integration

```text
verified Maintenance need and provider availability
   ↓
work_orders::mod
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

File-specific proposed acceptance (NotRun): Two administrative desk service proposals share provider slot but only one has confirmed reservation; facade displays two proposals, one reservation, and no second accepted order.

See [S05](../../MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md#s05). **NotRun.** Exercise the invariant with matching evidence, then stale or missing evidence, and retry using the original input identity. No stock, money, safety or other owner effect may follow by inference.
