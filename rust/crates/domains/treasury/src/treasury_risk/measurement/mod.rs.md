# Ownership

This file owns the treasury risk / measurement module surface contract for Treasury `treasury_risk/measurement`. The planned target `src/treasury_risk/measurement/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 747.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 747 for `rust/crates/domains/treasury/src/treasury_risk/measurement/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep measured balances, scenario projections and exposure signals distinct. Preserve period/cutoff and delegate reusable math. An alert or crisis plan is inert; no automatic remittance, sanctions decision, risky proposal execution or change of authority. Expose declared child interfaces: `cash_flow_at_risk_result.rs`, `duration_gap_result.rs`, `earnings_at_risk_result.rs`, `expected_shortfall_result.rs`, `repricing_gap_result.rs`, `risk_model_reference.rs`, `value_at_risk_inputs.rs`, `value_at_risk_result.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: risk measurement output retains metric identity and method edition; missing output is not zero; direct owner interfaces are exactly risk_model_reference.rs, value_at_risk_inputs.rs, value_at_risk_result.rs, expected_shortfall_result.rs, cash_flow_at_risk_result.rs, earnings_at_risk_result.rs, repricing_gap_result.rs, duration_gap_result.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `cash_flow_at_risk_result.rs.md`, `duration_gap_result.rs.md`, `earnings_at_risk_result.rs.md`, `expected_shortfall_result.rs.md`, `repricing_gap_result.rs.md`, `risk_model_reference.rs.md`, `value_at_risk_inputs.rs.md`, `value_at_risk_result.rs.md`.

# Integration

```text
approved assumptions and qualified historical cash facts
   ↓
treasury risk / measurement module surface
   ↓
Treasury forecasting and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible treasury risk / measurement module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnavailable`, `AssumptionMissing`, `UnverifiedObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `SnapshotId`, `AssumptionEdition`, `AsOf`, `Currency`, `UncertaintyRef`, `ExposureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture one measured output 0 and another unevaluated measurement return explicit zero and unavailable with method references.

Case trace: [p](../../../TREASURY-ACCEPTANCE-157.md#p).

Apply [P](../../../TREASURY-ACCEPTANCE-157.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
