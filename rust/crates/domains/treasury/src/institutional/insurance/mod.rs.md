# Ownership

This file owns the institutional / insurance module surface contract for Treasury `institutional/insurance`. The planned target `src/institutional/insurance/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 891.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Separate mandate, institution, account ownership, exposure and verified authority. No protection, financial approval or banking right follows from a label. All existing Book types and unknown custom scopes use qualified extensions. Expose declared child interfaces: `claims_cash_flow_reference.rs`, `insurance_funding_plan.rs`, `insurance_treasury_profile.rs`, `premium_cash_flow_reference.rs`, `reserve_liquidity_requirements.rs`. Import is inert and cannot approve or move money.

Facade scopes premium_cash_flow_reference and claims_cash_flow_reference to an insurer's own records and distinguishes predicted and verified observations.

# Integration

```text
qualified treasury mandates, owner references and book scope
   ↓
institutional / insurance module surface
   ↓
scoped treasury records and provider review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible institutional / insurance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MandateMissing`, `ScopeMismatch`, `AccountUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MandateRef`, `Scope`, `InstitutionId`, `AccountRef`, `EffectiveInterval`, `ClassificationEdition`, `SourceOwner`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two insurers with same display name and USD100 forecast separately retain scope; request for insurer A excludes B's record even if amounts match.

Apply [K](../../../TREASURY-ACCEPTANCE-157.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
