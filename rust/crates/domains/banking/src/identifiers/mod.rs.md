# Ownership

This file owns the identifiers module surface contract for Banking `identifiers`. The planned target `src/identifiers/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 526.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Expose declared child interfaces: `account_identifier.rs`, `branch_identifier.rs`, `custom/`, `identifier.rs`, `identifier_namespace.rs`, `identifier_registry.rs`, `identifier_validation.rs`, `institution_identifier.rs`, `international/`, `national/`. Import is inert and cannot approve or move money.

Resolve external identifiers with their issuer, scheme and Book scope; never use a raw string as a global key.

# Integration

```text
qualified institution and account evidence
   ↓
identifiers module surface
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible identifiers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two institutions issue reference 123 for separate Books, yielding distinct scoped identifiers while preserving original text.

Apply [A](../../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
