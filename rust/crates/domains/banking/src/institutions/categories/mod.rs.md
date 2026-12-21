# Ownership

This file owns the institutions / categories module surface contract for Banking `institutions/categories`. The planned target `src/institutions/categories/mod.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 485.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Expose declared child interfaces: `central_bank.rs`, `commercial_bank.rs`, `cooperative_bank.rs`, `credit_union.rs`, `custom_institution.rs`, `development_bank.rs`, `digital_bank.rs`, `electronic_money_provider.rs`, `microfinance.rs`, `mobile_money_provider.rs`, `payment_service_provider.rs`. Import is inert and cannot approve or move money.

Institution categories are descriptive directory attributes and cannot qualify an account as connected.

# Integration

```text
qualified institution and account evidence
   ↓
institutions / categories module surface
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible institutions / categories module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A directory institution categorized commercial remains directory-only and exposes no verified balance or connection evidence.

Apply [A](../../../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
