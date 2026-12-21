# Ownership

This file owns the foundation module surface contract for Banking `foundation`. The planned target `src/foundation/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 393.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Expose declared child interfaces: `bank_account_id.rs`, `banking_id.rs`, `banking_reference.rs`, `banking_status.rs`, `connection_id.rs`, `effective_time.rs`, `extensions.rs`, `institution_id.rs`, `invariants.rs`, `match_id.rs`, `observation_id.rs`, `reconciliation_id.rs`, `revision.rs`, `statement_id.rs`, `transaction_id.rs`. Import is inert and cannot approve or move money.

The facade exposes stable source identifiers and exact value types without resolving by display label.

# Integration

```text
qualified institution and account evidence
   ↓
foundation module surface
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two scoped observation IDs share a display label, and the foundation returns distinct typed IDs without using matching text as identity.

Apply [A](../../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
