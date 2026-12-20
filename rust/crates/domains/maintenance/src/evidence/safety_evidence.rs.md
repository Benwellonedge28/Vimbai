<!-- Safety Evidence evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned Maintenance record and eligibility contract for `evidence::safety_evidence`, implemented at `src/evidence/safety_evidence.rs` only after applicable gates are qualified. The pinned owner design declares `src/evidence/safety_evidence.rs` at line 2444.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Keep protected qualified authority evidence scope and validity explicit. Observation, competence, qualified determination and operative decision are independent.

# Integration

~~~text
verified records, observations and competent reviewers
   ↓
Safety Evidence evidence shape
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

**Proposed; NotRun.** NotRun. A new failure report has the same title and component count as an older one but references a different scoped serial. Preserve distinct facts and require verification before linking causes or release. Independently at this leaf, exercise the declared output fields: Keep the qualified source_id for edition A. When edition B is staged but has no independent source result, return B as unqualified in status; matching displayed values do not move the old evidence to B. Observe no owner write.
