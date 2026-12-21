# Ownership

This file owns the planned Maintenance record and eligibility contract for `obsolescence::mod`, implemented at `src/obsolescence/mod.rs` only after applicable gates are qualified.


Exact planned placement: [pinned master](../../MAINTENANCE-DESIGN.md) at source line 2050; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own physical operating instructions, equipment control, safety authority, inventory custody, settlement or ledger posting. External effects require independently verified owner outcomes.

# Invariants

Expose obsolescence evidence and proposals without procurement or operating authority. Observation, competence, qualified determination and operative decision are independent.

Reconciliation rule: Compose manufacturer_support_reference, technical_support_expiry and recommendation as ordinary furniture catalogue/service-support record provenance; a recommendation does not make replacement purchase or disposal records. Explicit child contracts: `compatibility_reference.rs`, `component_discontinuation.rs`, `manufacturer_support_reference.rs`, `obsolescence_observation.rs`, `operational_risk_reference.rs`, `recommendation.rs`, `replacement_candidate.rs`, `spare_part_availability.rs`, `technical_support_expiry.rs`.

# Integration

```text
verified records, observations and competent reviewers
   ↓
obsolescence::mod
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

File-specific acceptance (NotRun): Desk model's support expiry passes; facade displays expired supplier support and an advisory replacement record, no disposal, purchase, or accounting evidence.

See [E08](../../MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md#e08). **NotRun.** Assert the invariant above against the qualified fixture and its nearby missing or wrong-edition variant; replay with original IDs and check no unowned effect occurred.
