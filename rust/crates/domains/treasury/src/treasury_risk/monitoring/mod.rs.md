# Ownership

This file owns the treasury risk / monitoring module surface contract for Treasury `treasury_risk/monitoring`. The planned target `src/treasury_risk/monitoring/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 770.

Exact repository placement verified against [pinned master](../../../TREASURY-DESIGN.md) line 770 for `rust/crates/domains/treasury/src/treasury_risk/monitoring/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep measured balances, scenario projections and exposure signals distinct. Preserve period/cutoff and delegate reusable math. An alert or crisis plan is inert; no automatic remittance, sanctions decision, risky proposal execution or change of authority. Expose declared child interfaces: `risk_breach.rs`, `risk_budget.rs`, `risk_dashboard_inputs.rs`, `risk_limit_reference.rs`, `risk_snapshot.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: monitoring surface lists historical observation metadata without asserting real-time completeness; direct owner interfaces are exactly risk_snapshot.rs, risk_budget.rs, risk_limit_reference.rs, risk_breach.rs, risk_dashboard_inputs.rs. Merely importing the facade has no effects.

Exact direct planned child contracts: `risk_breach.rs.md`, `risk_budget.rs.md`, `risk_dashboard_inputs.rs.md`, `risk_limit_reference.rs.md`, `risk_snapshot.rs.md`.

# Integration

```text
approved assumptions and qualified historical cash facts
   ↓
treasury risk / monitoring module surface
   ↓
Treasury forecasting and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible treasury risk / monitoring module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnavailable`, `AssumptionMissing`, `UnverifiedObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `SnapshotId`, `AssumptionEdition`, `AsOf`, `Currency`, `UncertaintyRef`, `ExposureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Snapshot S1 complete and S2 marked interrupted share first page count; reader returns their distinct coverage statuses.

Case trace: [p](../../../TREASURY-ACCEPTANCE-157.md#p).

Apply [P](../../../TREASURY-ACCEPTANCE-157.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
