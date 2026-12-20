<!-- Src Integration Accounting composition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the declared module boundary and its named canonical children: `accounting_account_reference.rs`, `accounting_actual_query.rs`, `accounting_actual_snapshot.rs`, `accounting_basis_reference.rs`, `accounting_correction_observation.rs`, `accounting_evidence.rs`, `budget_actual_mapping.rs`. The pinned owner design declares `src/integration/accounting/mod.rs` at line 2232.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Accounting actuals must be independently posted where required; a budget entry is never a journal. Expose declared child interfaces: `accounting_account_reference.rs`, `accounting_actual_query.rs`, `accounting_actual_snapshot.rs`, `accounting_basis_reference.rs`, `accounting_correction_observation.rs`, `accounting_evidence.rs`, `budget_actual_mapping.rs`. Importing them does not authorize a mutation. Preserve child authority for `accounting_account_reference.rs`, `accounting_actual_query.rs`, `accounting_actual_snapshot.rs`, `accounting_basis_reference.rs`, `accounting_correction_observation.rs`, `accounting_evidence.rs`, `budget_actual_mapping.rs`; declaring these interfaces does not accept a record or create an owner effect.

# Integration

~~~text
approved scope, policy and source results
   ↓
Src Integration Accounting composition contract
   ↓
qualification of actual values and authoritative accounting basis
~~~

# Scalability

No semantic limit is imposed on eligible integration / accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. Independently exercise the boundary with `accounting_account_reference.rs`, `accounting_actual_query.rs`, `accounting_actual_snapshot.rs`, `accounting_basis_reference.rs`, `accounting_correction_observation.rs`, `accounting_evidence.rs`, `budget_actual_mapping.rs`. Remove a prerequisite from the synthetic manifest: report incomplete data without substituting a different child result or creating a source effect.
