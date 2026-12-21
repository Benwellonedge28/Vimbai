# Ownership

This file owns the institutional / foundations module surface contract for Treasury `institutional/foundations`. The planned target `src/institutional/foundations/mod.rs` appears in the [pinned master](../../../TREASURY-DESIGN.md) at source line 899.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Separate mandate, institution, account ownership, exposure and verified authority. No protection, financial approval or banking right follows from a label. All existing Book types and unknown custom scopes use qualified extensions. Expose declared child interfaces: `endowment_income_reference.rs`, `foundation_treasury_profile.rs`, `restricted_fund_reference.rs`, `spending_policy_reference.rs`, `sustainable_funding_plan.rs`. Import is inert and cannot approve or move money.

Facade preserves restricted_fund_reference and spending_policy_reference without equating restriction classification with permission to spend.

# Integration

```text
qualified treasury mandates, owner references and book scope
   ↓
institutional / foundations module surface
   ↓
scoped treasury records and provider review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible institutional / foundations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MandateMissing`, `ScopeMismatch`, `AccountUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MandateRef`, `Scope`, `InstitutionId`, `AccountRef`, `EffectiveInterval`, `ClassificationEdition`, `SourceOwner`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A foundation shows USD100 restricted and USD60 verified unrestricted; restricted USD100 contributes zero to available unrestricted balance.

Apply [K](../../../TREASURY-ACCEPTANCE-157.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
