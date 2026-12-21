# Ownership

This file owns the planned Maintenance record and eligibility contract for `testing::verification`, implemented at `src/testing/verification.rs` only after applicable gates are qualified.

Exact planned location: [pinned master](../../MAINTENANCE-DESIGN.md) line 1836; design only, not implementation or execution evidence.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Match evidence to procedure edition, test scope and competent owner. Measure and verify scope first; neither a passed test nor inspection alone is a qualified release.

Reconciliation rule: Verification metadata specifies exact external test-evidence identity and cannot infer equipment clearance.

# Integration

```text
competent inspection and measurement owner
   ↓
testing::verification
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

File-specific proposed acceptance (NotRun): Test evidence X1 has verification result and X2 has no result; X2 remains unverified.

See [E03](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e03). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
