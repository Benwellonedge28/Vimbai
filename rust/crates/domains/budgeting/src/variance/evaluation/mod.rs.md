<!-- Src Variance Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src variance evaluation module surface and declared child composition, including `metric_direction.rs`, `variance_classification.rs`, `variance_evidence.rs`, `variance_policy.rs`, `variance_threshold.rs`. The pinned owner design declares `src/variance/evaluation/mod.rs` at line 1671.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Align source editions, scope, periods and basis before comparing. Unknown actual is not zero, percentage with zero denominator is undefined, and unexplained residual is retained. Alerts cannot correct authority or post. Expose declared child interfaces: `metric_direction.rs`, `variance_classification.rs`, `variance_evidence.rs`, `variance_policy.rs`, `variance_threshold.rs`. Importing them does not authorize a mutation. Keep the previously verified interfaces `metric_direction.rs`, `variance_classification.rs`, `variance_evidence.rs`, `variance_policy.rs`, `variance_threshold.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified budget and actual snapshots
   ↓
Src Variance Evaluation composition boundary
   ↓
performance reporting and owner review
~~~

# Scalability

No semantic limit is imposed on eligible variance / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `VarianceUndefined`, `ActualMissing`, `BasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MetricId`, `BudgetEdition`, `ActualSnapshot`, `Scope`, `Currency`, `VarianceSign`, `Residual`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 0 budget with USD 15 verified actual gives an absolute difference of USD 15 under the fixture convention and an undefined relative percentage, never 0%. Exercise the composition with the verified neighboring interfaces `metric_direction.rs`, `variance_classification.rs`, `variance_evidence.rs`, `variance_policy.rs`, `variance_threshold.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
