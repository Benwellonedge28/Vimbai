<!-- Price Volume Decomposition evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the price volume decomposition verification fixture for Budgeting `tests/variance`. The pinned owner design declares `tests/variance/price_volume_decomposition.rs` at line 3439.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Align source editions, scope, periods and basis before comparing. Unknown actual is not zero, percentage with zero denominator is undefined, and unexplained residual is retained. Alerts cannot correct authority or post. Use an isolated scoped fixture for price volume decomposition. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

# Integration

~~~text
qualified budget and actual snapshots
   ↓
Price Volume Decomposition evidence boundary
   ↓
performance reporting and owner review
~~~

# Scalability

No semantic limit is imposed on eligible price volume decomposition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `VarianceUndefined`, `ActualMissing`, `BasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MetricId`, `BudgetEdition`, `ActualSnapshot`, `Scope`, `Currency`, `VarianceSign`, `Residual`, `Completeness`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A USD 0 budget with USD 15 verified actual gives an absolute difference of USD 15 under the fixture convention and an undefined relative percentage, never 0%. At the price volume decomposition boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Align source editions, scope, periods and basis before comparing. Compare the independent source result, not an inferred write.
