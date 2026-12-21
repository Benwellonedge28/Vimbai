# Ownership

This file owns the treasury risk / stress testing module surface contract for Treasury `treasury_risk/stress_testing`. The planned target `src/treasury_risk/stress_testing/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 758.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 758 for `rust/crates/domains/treasury/src/treasury_risk/stress_testing/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep measured balances, scenario projections and exposure signals distinct. Preserve period/cutoff and delegate reusable math. An alert or crisis plan is inert; no automatic remittance, sanctions decision, risky proposal execution or change of authority. Expose declared child interfaces: `combined_scenario.rs`, `counterparty_failure.rs`, `currency_shock.rs`, `funding_withdrawal.rs`, `interest_rate_shock.rs`, `liquidity_shock.rs`, `revenue_shock.rs`, `stress_result.rs`, `stress_scenario.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: scenario record preserves assumption edition and labels hypothetical outputs independently from observed outcomes; direct owner interfaces are exactly stress_scenario.rs, liquidity_shock.rs, currency_shock.rs, interest_rate_shock.rs, funding_withdrawal.rs, counterparty_failure.rs, revenue_shock.rs, combined_scenario.rs, stress_result.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `combined_scenario.rs.md`, `counterparty_failure.rs.md`, `currency_shock.rs.md`, `funding_withdrawal.rs.md`, `interest_rate_shock.rs.md`, `liquidity_shock.rs.md`, `revenue_shock.rs.md`, `stress_result.rs.md`, `stress_scenario.rs.md`.

# Integration

```text
approved assumptions and qualified historical cash facts
   ↓
treasury risk / stress testing module surface
   ↓
Treasury forecasting and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible treasury risk / stress testing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnavailable`, `AssumptionMissing`, `UnverifiedObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `SnapshotId`, `AssumptionEdition`, `AsOf`, `Currency`, `UncertaintyRef`, `ExposureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two scenario outputs equal numerically but use different stress assumption editions; they remain separate hypothetical rows.

Case trace: [p](../../../TREASURY-ACCEPTANCE-157.md#p).

Apply [P](../../../TREASURY-ACCEPTANCE-157.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
