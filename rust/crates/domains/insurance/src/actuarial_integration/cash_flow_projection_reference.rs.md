<!-- Cash Flow Projection Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the cash flow projection reference contract for Insurance `actuarial_integration`. The planned target `src/actuarial_integration/cash_flow_projection_reference.rs` is declared in its pinned owner design, line 894.

# Does not own

This file does not own actuarial algorithms, identity, access grants, Accounting recognition, ledger posting or movement of money.

# Invariants

Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. For cash flow projection reference, pin the basis, model edition, exact input units, cutoff and observed-versus-assumed status. Revaluation appends a new result, never overwrites a prior qualified snapshot.

# Integration

~~~text
frozen approved model inputs and verified owner references
   ↓
Cash Flow Projection Reference
   ↓
actuarial review and Accounting
~~~

# Scalability

No semantic limit is imposed on eligible cash flow projection reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotIncomplete`, `MeasurementUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Change assumptions after a USD75 estimate. Preserve the original estimate, create a new reviewed edition and make no journal or payment automatically. In the cash flow projection reference projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
