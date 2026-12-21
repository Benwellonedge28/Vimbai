<!-- Accounting Contract evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the accounting contract verification fixture for Budgeting `tests/integration`. The pinned owner design declares `tests/integration/accounting_contract.rs` at line 3485.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Use an isolated scoped fixture for accounting contract. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

# Integration

~~~text
approved scope, policy and source results
   ↓
Accounting Contract evidence boundary
   ↓
qualified control review and owner ports
~~~

# Scalability

No semantic limit is imposed on eligible accounting contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. At the accounting contract boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Evidence refers to an exact scoped source revision. Compare the independent source result, not an inferred write.
