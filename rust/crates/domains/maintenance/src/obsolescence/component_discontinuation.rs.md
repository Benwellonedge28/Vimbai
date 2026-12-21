<!-- Maintenance component discontinuation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `obsolescence::component_discontinuation`, implemented at `src/obsolescence/component_discontinuation.rs` only after applicable gates are qualified.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Record qualified manufacturer status and source date, not unavailability inference. Observation, competence, qualified determination and operative decision are independent.

# Integration

~~~text
verified records, observations and competent reviewers
   ↓
Maintenance component discontinuation contract
   ↓
Maintenance condition and independent evidence review
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Process bounded work with continuation and record exact verified coverage; no partial batch is silently qualified.

# Determinism

Use qualified effective clock, immutable scope and original operation identity. Sequence observations and decisions using authoritative order, not arrival. Identical replay cannot create a new qualifying effect.

# Resource safety

Use safe Rust, redact before logging or disclosure, and release resource leases on cancellation. Do not hold a storage transaction over independent owner calls. This boundary cannot call machine controls.

# Errors

Distinguish EvidenceMismatch / SourceUnavailable. Preserve unknown effects by original ID and reject stale or unqualified authority before changes.

# Serialization

Use versioned typed representations for `object_id, source_id, edition, status, observed_at`. Preserve missing, withheld, zero and invalid independently, plus exact units when applicable.

# Testing

**Proposed; NotRun.** A new failure report has the same title and component count as an older one but references a different scoped serial. Preserve distinct facts and require verification before linking causes or release. Verify the component discontinuation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
