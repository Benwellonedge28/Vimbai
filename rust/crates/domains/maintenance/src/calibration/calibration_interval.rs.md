# Ownership

This file owns the planned Maintenance record and eligibility contract for `calibration::calibration_interval`, implemented at `src/calibration/calibration_interval.rs` only after applicable gates are qualified.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1778; design only, not implementation or execution evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Reference authorized validity interval without guessing or resetting automatically. Measure and verify scope first; neither a passed test nor inspection alone is a qualified release.

Reconciliation rule: A recorded interval descriptor retains its source edition; historical observations are not retroactively relabelled.

# Integration

```text
competent inspection and measurement owner
   ↓
calibration::calibration_interval
   ↓
Maintenance evidence and quality review
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish MeasurementUnqualified / TestBlocked. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `instrument_or_test_id, edition, criterion_ref, acceptance_ref`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

File-specific proposed acceptance (NotRun): Interval I2 supersedes I1 but earlier certificate C1 remains linked to I1 in historical view.

See [E03](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e03). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
