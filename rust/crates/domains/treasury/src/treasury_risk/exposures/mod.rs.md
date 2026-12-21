# Ownership

This file owns the treasury risk / exposures module surface contract for Treasury `treasury_risk/exposures`. The planned target `src/treasury_risk/exposures/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 736.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 736 for `rust/crates/domains/treasury/src/treasury_risk/exposures/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep measured balances, scenario projections and exposure signals distinct. Preserve period/cutoff and delegate reusable math. An alert or crisis plan is inert; no automatic remittance, sanctions decision, risky proposal execution or change of authority. Expose declared child interfaces: `concentration_exposure.rs`, `counterparty_exposure_reference.rs`, `currency_exposure_reference.rs`, `interest_rate_exposure.rs`, `liquidity_exposure.rs`, `refinancing_exposure.rs`, `settlement_exposure_reference.rs`, `treasury_exposure.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: risk exposure reader keeps source currency, scope and observation date visible; direct owner interfaces are exactly treasury_exposure.rs, liquidity_exposure.rs, currency_exposure_reference.rs, interest_rate_exposure.rs, refinancing_exposure.rs, counterparty_exposure_reference.rs, settlement_exposure_reference.rs, concentration_exposure.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `concentration_exposure.rs.md`, `counterparty_exposure_reference.rs.md`, `currency_exposure_reference.rs.md`, `interest_rate_exposure.rs.md`, `liquidity_exposure.rs.md`, `refinancing_exposure.rs.md`, `settlement_exposure_reference.rs.md`, `treasury_exposure.rs.md`.

# Integration

```text
approved assumptions and qualified historical cash facts
   ↓
treasury risk / exposures module surface
   ↓
Treasury forecasting and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible treasury risk / exposures module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnavailable`, `AssumptionMissing`, `UnverifiedObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `SnapshotId`, `AssumptionEdition`, `AsOf`, `Currency`, `UncertaintyRef`, `ExposureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic same-size exposure from two Books returns two distinct rows with distinct observation references, not a combined balance.

Case trace: [p](../../../TREASURY-ACCEPTANCE-157.md#p).

Apply [P](../../../TREASURY-ACCEPTANCE-157.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
