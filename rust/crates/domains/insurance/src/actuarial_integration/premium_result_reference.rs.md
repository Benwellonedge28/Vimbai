<!-- Premium Result Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the premium result reference contract for Insurance `actuarial_integration`. The pinned owner design declares `src/actuarial_integration/premium_result_reference.rs` at line 895.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. For premium result reference, pin the actuarial integration record and its effective interval. Linked reference or upstream status does not advance a downstream state without its owner evidence.

# Integration

~~~text
frozen approved model inputs and verified owner references
   ↓
Premium Result Reference evidence boundary
   ↓
actuarial review and Accounting
~~~

# Scalability

No semantic limit is imposed on eligible premium result reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotIncomplete`, `MeasurementUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Change assumptions after a USD75 estimate. Preserve the original estimate, create a new reviewed edition and make no journal or payment automatically. At the premium result reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: Linked reference or upstream status does not advance a downstream state without its owner evidence. Compare source result, not an inferred write.
