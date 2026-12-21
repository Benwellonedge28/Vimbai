# Ownership

This file owns the institutional / financial institutions module surface contract for Treasury `institutional/financial_institutions`. The planned target `src/institutional/financial_institutions/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 907.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Separate mandate, institution, account ownership, exposure and verified authority. No protection, financial approval or banking right follows from a label. All existing Book types and unknown custom scopes use qualified extensions. Expose declared child interfaces: `deposit_liability_inputs.rs`, `institutional_funding_plan.rs`, `institutional_treasury_profile.rs`, `intraday_liquidity.rs`, `regulatory_liquidity_inputs.rs`, `wholesale_funding_inputs.rs`. Import is inert and cannot approve or move money.

Facade keeps deposit_liability_inputs and wholesale_funding_inputs explicitly owner-scoped and distinct from intraday_liquidity observations.

# Integration

```text
qualified treasury mandates, owner references and book scope
   ↓
institutional / financial institutions module surface
   ↓
scoped treasury records and provider review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible institutional / financial institutions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MandateMissing`, `ScopeMismatch`, `AccountUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MandateRef`, `Scope`, `InstitutionId`, `AccountRef`, `EffectiveInterval`, `ClassificationEdition`, `SourceOwner`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two institutions named Bank X have equal USD100 records; owner A query returns its own record and not B's funding reference.

Apply [K](../../../TREASURY-ACCEPTANCE-157.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
