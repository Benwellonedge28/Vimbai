# Ownership

This file owns the planned Maintenance record and eligibility contract for `calibration::mod`, implemented at `src/calibration/mod.rs` only after applicable gates are qualified.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1776; design only, not implementation or execution evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose calibration records and verification, not practical calibration procedures. Measure and verify scope first; neither a passed test nor inspection alone is a qualified release.

Reconciliation rule: The facade composes instrument and certificate metadata as separate record types; missing review stays missing and import is inert. Exact direct child contracts: `affected_measurement_review.rs`, `as_found_result.rs`, `as_left_result.rs`, `calibration_certificate.rs`, `calibration_interval.rs`, `calibration_reference.rs`, `calibration_requirement.rs`, `measurement_uncertainty.rs`, `out_of_tolerance.rs`, `reference_standard.rs`, `tolerance_reference.rs`, `verification.rs`.

# Integration

```text
competent inspection and measurement owner
   ↓
calibration::mod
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

File-specific proposed acceptance (NotRun): Instrument A edition 2 has certificate C1 for edition 1 only; expect unmatched edition and no release decision.

See [E03](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e03). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
