<!-- Projects environmental risk reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `risk/environmental_risk_reference.rs` boundary inside Projects. Its corresponding implementation path is `src/risk/environmental_risk_reference.rs`.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. Risk plans, verified mitigation and residual assessment are different states; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Bind competent risk assessment and affected area with appropriate disclosure limits. Risk plans, verified mitigation and residual assessment are different states.

# Integration

~~~text
Risk and authorized project observation owners
   ↓
Projects environmental risk reference contract
   ↓
Projects risk coordination
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least AssessmentUnavailable / IncomparableBasis. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `risk_id, scope, assessment_edition, effect_unit, evidence_ref` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** Record attendance and a proposed mitigation; no official consultation decision or residual risk reduction is inferred. Denied readers cannot retrieve identifiers from error payloads or totals. Verify the environmental risk reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
