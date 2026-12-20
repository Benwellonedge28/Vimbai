<!-- Maintenance independent verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `quality::independent_verification`, implemented at `src/quality/independent_verification.rs` only after applicable gates are qualified.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Verify reviewer independence and scoped evidence without duplicating authorization. Measure and verify scope first; neither a passed test nor inspection alone is a qualified release.

# Integration

~~~text
competent inspection and measurement owner
   ↓
Maintenance independent verification contract
   ↓
Maintenance evidence and quality review
~~~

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

**Proposed; NotRun.** Attach a qualified certificate to instrument A while its earlier observed reading came from instrument B. Keep the test status unresolved until correct evidence exists; preserve as-found and as-left separately. Verify the independent verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
