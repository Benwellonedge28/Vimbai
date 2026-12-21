<!-- Src Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contracts module surface and declared child composition, including `accounting_provider.rs`, `calculation_provider.rs`, `commands.rs`, `identity_provider.rs`, `ledger_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `queries.rs`, `repository.rs`, `risk_provider.rs`, `taxation_provider.rs`. The pinned owner design declares `src/contracts/mod.rs` at line 484.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Stable debtor, customer account, invoice and obligation identities differ. A quote, draft invoice or paused subscription does not create an open receivable; once eligible, preserve original due basis, exact currency and source revision. Issuance and recognition are independently qualified. Expose declared child interfaces: `accounting_provider.rs`, `authority_provider.rs`, `calculation_provider.rs`, `commands.rs`, `identity_provider.rs`, `ledger_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `queries.rs`, `repository.rs`, `risk_provider.rs`, `settlement_provider.rs`, `taxation_provider.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `accounting_provider.rs`, `calculation_provider.rs`, `commands.rs`, `identity_provider.rs`, `ledger_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `queries.rs`, `repository.rs`, `risk_provider.rs`, `taxation_provider.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
issued documents and qualified source owner decisions
   ↓
Src Contracts composition boundary
   ↓
scoped open-item register
~~~

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnissuedSource`, `ScopeMismatch`, `DuplicateObligation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DebtorId`, `OpenItemId`, `BookScope`, `SourceRef`, `SourceRevision`, `DuePeriod`, `Currency`, `Amount`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An issued USD 100 invoice appears once when accepted by its owner; a retry cannot add another USD 100. A quote with equal number or name under another Book never joins it. Exercise the composition with the verified neighboring interfaces `accounting_provider.rs`, `calculation_provider.rs`, `commands.rs`, `identity_provider.rs`, `ledger_provider.rs`, `operation_outcome.rs`, `policy_provider.rs`, `queries.rs`, `repository.rs`, `risk_provider.rs`, `taxation_provider.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
