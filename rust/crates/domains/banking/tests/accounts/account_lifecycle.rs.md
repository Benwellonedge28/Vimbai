# Ownership

This file owns the account lifecycle verification fixture for Banking `tests/accounts`. The planned target `tests/accounts/account_lifecycle.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at pinned source line 3156.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Exercise account lifecycle with inert source, scoped IDs, qualified expected values and a failing case. Compare exact original evidence; no real connector or funds movement.

Lifecycle observations are versioned separately from account identity and usable availability.

# Integration

```text
qualified institution and account evidence
   ↓
account lifecycle
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible account lifecycle work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Retire account A after cut 10 and reread historical cut 9; earlier evidence remains traceable while current account does not qualify as presently active.

Shared acceptance context: Apply [A](../../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
