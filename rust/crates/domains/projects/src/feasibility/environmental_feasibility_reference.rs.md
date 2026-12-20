<!-- Projects environmental feasibility reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `feasibility/environmental_feasibility_reference.rs` boundary inside Projects. Its corresponding implementation path is `src/feasibility/environmental_feasibility_reference.rs`.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. An unknown mandatory requirement blocks qualification; preserve draft scenario; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Bind complete or pending owner environmental determination to current scope. An unknown mandatory requirement blocks qualification; preserve draft scenario.

# Integration

~~~text
reviewed constraints and competent authorities
   ↓
Projects environmental feasibility reference contract
   ↓
Projects feasibility reviewers
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least MissingRequirement / BasisMismatch. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `case_edition, alternative_id, requirement_ref, result, evidence_ref` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** One business-case alternative has an expected better payback and missing required approval. Keep comparative estimates and conditional feasibility, with no spend, approval or funding outcome. Verify the environmental feasibility reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
