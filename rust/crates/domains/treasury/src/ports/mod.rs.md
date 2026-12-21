# Ownership

This file owns the ports module surface contract for Treasury `ports`. The planned target `src/ports/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 1075.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Separate mandate, institution, account ownership, exposure and verified authority. No protection, financial approval or banking right follows from a label. All existing Book types and unknown custom scopes use qualified extensions. Expose declared child interfaces: `actuarial_provider.rs`, `asset_provider.rs`, `authorization_context.rs`, `budget_provider.rs`, `contract_provider.rs`, `currency_provider.rs`, `financial_instrument_provider.rs`, `financial_math_provider.rs`, `investment_provider.rs`, `ledger_balance_provider.rs`, `liability_provider.rs`, `market_data_provider.rs`, `optimization_provider.rs`, `payables_provider.rs`, `posting_confirmation.rs`, `receivables_provider.rs`, `risk_provider.rs`, `settlement_confirmation.rs`, `statistics_provider.rs`, `tax_result_provider.rs`, `transaction_context.rs`, `treasury_repository.rs`. Import is inert and cannot approve or move money.

Facade preserves external provider owner references and provenance as data and distinguishes balance observations from posting or settlement confirmation.

# Integration

```text
qualified treasury mandates, owner references and book scope
   ↓
ports module surface
   ↓
scoped treasury records and provider review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible ports module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MandateMissing`, `ScopeMismatch`, `AccountUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `MandateRef`, `Scope`, `InstitutionId`, `AccountRef`, `EffectiveInterval`, `ClassificationEdition`, `SourceOwner`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A provider returns USD100 observation scoped to A; another provider receipt scoped to B cannot qualify it and produces no settlement assertion.

Apply [K](../../TREASURY-ACCEPTANCE-157.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
