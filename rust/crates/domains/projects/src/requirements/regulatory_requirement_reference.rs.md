<!-- Regulatory Requirement Reference evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `requirements/regulatory_requirement_reference.rs` boundary inside Projects. Its corresponding implementation path is `src/requirements/regulatory_requirement_reference.rs`. The pinned owner design declares `src/requirements/regulatory_requirement_reference.rs` at line 882.

# Does not own

This file does not own policy decisions from external authorities, Money arithmetic, Accounting recognition, Ledger posting, or other domains’ resource commitments. A descriptive requirement is not a completed outcome.

# Invariants

Pin competent source, jurisdiction, edition, effective range and verified applicability; not legal advice. A descriptive requirement is not a completed outcome.

# Integration

~~~text
authorized decision or competent evidence owner
   ↓
Regulatory Requirement Reference evidence shape
   ↓
Projects requirements and acceptance
~~~

# Scalability

No semantic limit is imposed on valid Projects records. Use configurable operational work budgets, scoped pages or resumable batches; never turn a partial result into an authoritative complete one.

# Determinism

Keep injected time, applicable editions and source ordering stable across replay. When clocks tie, use authoritative revision ordering then stable IDs, not arrival order.

# Resource safety

Use safe Rust. Own bounded temporary allocations and release them on cancellation. Pause/resume with the original verified binding rather than snapshotting authority credentials.

# Errors

Model at least EvidenceMissing / Inapplicable. For unknown outcomes, retain the original operation identity and seek authoritative status rather than sending a new effect.

# Serialization

Use an explicit schema version and carry `requirement_id, source_edition, applicable_scope, evidence_state` as applicable. Treat absent, withheld, zero and invalid values independently.

# Testing

**Proposed; NotRun.** NotRun. Ten deliverables recorded, eight observed and six accepted; two corrective actions are complete without verification. Milestone and affected issues remain unresolved for the unaccepted portion. Independently at this leaf, exercise the declared output fields: Keep the qualified source_edition for edition A. When edition B is staged but has no independent source result, return B as unqualified in evidence_state; matching displayed values do not move the old evidence to B. Observe no owner write.
