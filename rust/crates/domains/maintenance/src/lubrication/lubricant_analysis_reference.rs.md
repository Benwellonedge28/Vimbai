<!-- Lubricant Analysis Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `lubrication::lubricant_analysis_reference`, implemented at `src/lubrication/lubricant_analysis_reference.rs` only after applicable gates are qualified. The pinned owner design declares `src/lubrication/lubricant_analysis_reference.rs` at line 1804.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Link qualified report and exact sample provenance. Only a competent source supplies instructions; these records describe qualification, not physical operations.

# Integration

~~~text
competent approved procedure and verification owners
   ↓
Lubricant Analysis Reference evidence boundary
   ↓
Maintenance administrative completion view
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish ProcedureUnqualified / ObservationUnavailable. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `scoped_object, qualification_ref, criterion_edition, observation_ref`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

**Proposed; NotRun.** **NotRun.** Record completion against a superseded procedure version. Maintain historical activity but do not qualify current acceptance using only that completion claim. At the lubricant analysis reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Link qualified report and exact sample provenance. Compare source result, not an inferred write.
