# Ownership

This file owns the planned Maintenance record and eligibility contract for `evidence::mod`, implemented at `src/evidence/mod.rs` only after applicable gates are qualified.


Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 2432; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose typed evidence references, not authority or raw document storage. Observation, competence, qualified determination and operative decision are independent.

Reconciliation rule: Compose evidence_reference, provenance, integrity_reference and contractor_evidence; office-service invoice attachment integrity does not by itself prove review or authority. Explicit child contracts: `approval_evidence.rs`, `calibration_evidence.rs`, `contractor_evidence.rs`, `diagnostic_evidence.rs`, `evidence_reference.rs`, `failure_evidence.rs`, `inspection_evidence.rs`, `integrity_reference.rs`, `labour_evidence.rs`, `material_evidence.rs`, `observation_evidence.rs`, `provenance.rs`, `release_evidence.rs`, `safety_evidence.rs`, `testing_evidence.rs`, `verification.rs`, `work_execution_evidence.rs`.

# Integration

```text
verified records, observations and competent reviewers
   ↓
evidence::mod
   ↓
Maintenance condition and independent evidence review
```

Bind scope and governing edition first; preserve source authority and prior durable facts.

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

File-specific acceptance (NotRun): A clerk supplies an invoice attachment with matching content digest but incorrect order ID. Facade returns integrity valid and order scope mismatch, no accepted review.

See [E08](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e08). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
