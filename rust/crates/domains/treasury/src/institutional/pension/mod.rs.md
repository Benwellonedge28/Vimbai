# Ownership

This file owns the institutional / pension module surface contract for Treasury `institutional/pension`. The planned target `src/institutional/pension/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 882.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Separate mandate, institution, account ownership, exposure and verified authority. No protection, financial approval or banking right follows from a label. All existing Book types and unknown custom scopes use qualified extensions. Expose declared child interfaces: `actuarial_cash_flow_reference.rs`, `benefit_payment_forecast.rs`, `contribution_forecast.rs`, `pension_funding_gap.rs`, `pension_liquidity_plan.rs`, `pension_treasury_profile.rs`. Import is inert and cannot approve or move money.

Facade keeps contribution_forecast and benefit_payment_forecast separate from actual position; actuarial_cash_flow_reference is evidence of forecast basis, not a receipt.

# Integration

```text
qualified treasury mandates, owner references and book scope
   ↓
institutional / pension module surface
   ↓
scoped treasury records and provider review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible institutional / pension module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MandateMissing`, `ScopeMismatch`, `AccountUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MandateRef`, `Scope`, `InstitutionId`, `AccountRef`, `EffectiveInterval`, `ClassificationEdition`, `SourceOwner`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A pension plan records forecast USD50 contribution and observed USD10; no USD50 increase to actual cash and no change to benefit obligations.

Apply [K](../../../TREASURY-ACCEPTANCE-157.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
