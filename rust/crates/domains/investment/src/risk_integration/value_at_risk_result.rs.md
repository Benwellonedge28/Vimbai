<!-- Value at risk result; planned design only, no implementation claimed. -->

# Ownership

This file owns Value at risk result read model and evidence qualification only.

# Does not own

This file does not own Trade or payment execution, applications for funds, final regulatory decision, external submission, or source mutations.

# Invariants

Retain qualified Risk calculation reference, scope/horizon/confidence and output currency without recomputing domain policy.

# Integration

~~~text
Qualified owner scope, instrument/position identity and existing observations
   ↓
Value at risk result
   ↓
Authorized scoped evidence consumers, advisory planning and independent review
~~~

# Scalability

Read pinned, scoped ranges with stable ordered keys; bound resources, expose partial coverage and retain cut in continuation.

# Determinism

Identify exact original subject, owner, typed Money/units, observation role, effective and recorded cuts, and rule edition.

# Resource safety

Safe Rust only, with checked arithmetic and resource budgets; no credential handling or effects from read paths.

# Errors

ScopeMismatch, EvidenceIncomplete, UnsupportedEdition, or SourceRevisionConflict.

# Serialization

Serialize original scoped IDs, source cut and independent status roles; absence, explicit zero and unknown differ.

# Testing

**Proposed; NotRun.** **Risk, mandate and hypothetical proposals (NotRun).** For a fully covered same-basis portfolio value USD100 with USD35 scoped issuer exposure, compare with an authorized 30% concentration limit and flag breach. A synthetic stress or rebalance outcome stays a proposal. Infeasible constraints produce Infeasible; no proposed or approved outcome can submit an order. Missing denominator leaves qualification unresolved. Additional module case: IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits.
