<!-- Projects post implementation review contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `benefits/post_implementation_review.rs` boundary inside Projects. Its corresponding implementation path is `src/benefits/post_implementation_review.rs`.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Project completion cannot qualify an expected gain as realized; no external dispatch, physical control, or financial effect.

# Invariants

Review realised outcomes after handover against original plan, retaining unreached and unmeasured targets. Project completion cannot qualify an expected gain as realized.

# Integration

~~~text
qualified measurement owner
   ↓
Projects post implementation review contract
   ↓
Projects benefit review
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least IncomparableMeasurement / EvidenceMissing. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `benefit_id, baseline_revision, observed_cut, unit, coverage` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Planned benefit is 20 units; baseline was 70 and verified after-state 82 using the same population. Realised difference is 12, not 20. Missing baseline, mixed units or changed population cannot qualify the result. Verify the post implementation review result tracks its own scoped evidence; an unavailable owner result stays unresolved.
