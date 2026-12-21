<!-- Cleaning Material Reference completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `cleaning::cleaning_material_reference`, implemented at `src/cleaning/cleaning_material_reference.rs` only after applicable gates are qualified. The pinned owner design declares `src/cleaning/cleaning_material_reference.rs` at line 1815.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Bind qualified approved material reference without giving quantities or composition. Only a competent source supplies instructions; these records describe qualification, not physical operations.

# Integration

~~~text
competent approved procedure and verification owners
   ↓
Cleaning Material Reference completeness evidence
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

**Proposed; NotRun.** NotRun. Record completion against a superseded procedure version. Maintain historical activity but do not qualify current acceptance using only that completion claim. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `scoped_object`, `qualification_ref`, `criterion_edition` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
