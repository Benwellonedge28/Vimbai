# Ownership

This file owns the jurisdictions module surface contract for Banking `jurisdictions`. The planned target `src/jurisdictions/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 568.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Expose declared child interfaces: `banking_jurisdiction_profile.rs`, `banking_licence_reference.rs`, `cross_border_profile.rs`, `deposit_protection_reference.rs`, `institution_registration_reference.rs`, `jurisdiction_history.rs`, `jurisdiction_reference.rs`, `regulatory_authority_reference.rs`. Import is inert and cannot approve or move money.

Jurisdiction labels refer to supplied edition and cannot establish an operating or compliance status.

# Integration

```text
qualified institution and account evidence
   ↓
jurisdictions module surface
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible jurisdictions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A record pinned to jurisdiction edition 4 retains edition 4 after edition 5 publication and returns no inferred authorization.

Apply [A](../../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
