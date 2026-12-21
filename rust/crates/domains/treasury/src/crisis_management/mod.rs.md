# Ownership

This file owns the crisis management module surface contract for Treasury `crisis_management`. The planned target `src/crisis_management/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 954.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Keep measured balances, scenario projections and exposure signals distinct. Preserve period/cutoff and delegate reusable math. An alert or crisis plan is inert; no automatic remittance, sanctions decision, risky proposal execution or change of authority. Expose declared child interfaces: `contingency_funding.rs`, `counterparty_failure.rs`, `crisis_monitoring.rs`, `currency_disruption.rs`, `emergency_liquidity_plan.rs`, `funding_crisis.rs`, `liquidity_crisis.rs`, `payment_priority_proposal.rs`, `recovery_plan.rs`. Import is inert and cannot approve or move money.

Facade keeps crisis_monitoring observations and contingency funding plan references distinct; forecast disruption is not an executed payment or confirmed inflow.

# Integration

```text
approved assumptions and qualified historical cash facts
   ↓
crisis management module surface
   ↓
Treasury forecasting and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible crisis management module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MethodUnavailable`, `AssumptionMissing`, `UnverifiedObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ScenarioId`, `SnapshotId`, `AssumptionEdition`, `AsOf`, `Currency`, `UncertaintyRef`, `ExposureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An anticipated USD20 funding receipt during a forecast deficit is displayed only as expected; verified current cash remains USD80 and no instruction is issued.

Apply [P](../../TREASURY-ACCEPTANCE-157.md#p) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
