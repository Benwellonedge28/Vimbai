# Ownership

This file owns the institutions module surface contract for Banking `institutions`. The planned target `src/institutions/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 472.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Expose declared child interfaces: `branches/`, `categories/`, `institution.rs`, `institution_alias.rs`, `institution_capability.rs`, `institution_classification.rs`, `institution_definition.rs`, `institution_identity.rs`, `institution_jurisdiction.rs`, `institution_name.rs`, `institution_registry.rs`, `institution_status.rs`, `lifecycle/`. Import is inert and cannot approve or move money.

Institution lookup maintains distinction between directory identity, aliases and Book-specific account references.

# Integration

```text
qualified institution and account evidence
   ↓
institutions module surface
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible institutions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two Books reference one institution ID by different aliases; account lookup returns only that Book's account, and neither alias changes historical linkage.

Apply [A](../../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
