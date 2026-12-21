<!-- Src Portfolios composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src portfolios module surface and declared child composition, including `insurance_portfolio.rs`, `portfolio_classification.rs`, `portfolio_exposure.rs`, `portfolio_membership.rs`, `portfolio_reconciliation.rs`, `portfolio_snapshot.rs`, `portfolio_transfer.rs`, `run_off_portfolio.rs`. The pinned owner design declares `src/portfolios/mod.rs` at line 862.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Forecasts, reserve estimates and referrals do not determine payment, journal posting or claim denial by themselves. Expose only mapped local interfaces: `insurance_portfolio.rs`, `portfolio_classification.rs`, `portfolio_exposure.rs`, `portfolio_membership.rs`, `portfolio_reconciliation.rs`, `portfolio_snapshot.rs`, `portfolio_transfer.rs`, `run_off_portfolio.rs`. Importing the module does not advance a business state. Keep the previously verified interfaces `insurance_portfolio.rs`, `portfolio_classification.rs`, `portfolio_exposure.rs`, `portfolio_membership.rs`, `portfolio_reconciliation.rs`, `portfolio_snapshot.rs`, `portfolio_transfer.rs`, `run_off_portfolio.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
frozen approved model inputs and verified owner references
   ↓
Src Portfolios composition boundary
   ↓
actuarial review and Accounting
~~~

# Scalability

No semantic limit is imposed on eligible portfolios module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotIncomplete`, `MeasurementUnqualified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `population_cutoff`, `assumption_edition`, `measurement_ref`, `scenario_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Change assumptions after a USD75 estimate. Preserve the original estimate, create a new reviewed edition and make no journal or payment automatically. Exercise the composition with the verified neighboring interfaces `insurance_portfolio.rs`, `portfolio_classification.rs`, `portfolio_exposure.rs`, `portfolio_membership.rs`, `portfolio_reconciliation.rs`, `portfolio_snapshot.rs`, `portfolio_transfer.rs`, `run_off_portfolio.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
