# Ownership

This file owns the error contract for Accounting `src`. The planned target `src/error.rs` appears in the [pinned master](../ACCOUNTING-DESIGN.md) at pinned source line 327.

# Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment.

# Invariants

Accounting owns recognition and journal intent, Ledger Core validates and Ledger Services supplies durable receipt. Query or command acknowledgement cannot qualify a statement value as posted. Prior compatibility stays versioned and errors distinguish unavailable from denied. Keep error attached to the named src record and its scoped validity; distinguish missing, requested, accepted and independently verified.

Distinguish missing owner outcome, conflicting original identity and pre-validation refusal. Neither timeouts nor matching totals can prove posting.

# Integration

```text
authorized business commands and Ledger Services receipts
   ↓
error
   ↓
Accounting recognition and reporting
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnqualifiedSource`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `PolicyEdition`, `SourceRefs`, `IntentRef`, `PostingReceipt`, `SnapshotId`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Return unresolved after owner handoff with original operation ID, then qualify independently confirmed receipt on lookup. A changed request under same identity remains a conflict and does not create a second journal.

Shared acceptance context: Apply [L](../ACCOUNTING-ACCEPTANCE-154.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


## As built, 2027-01-02

Built in `error.rs`. Tested by `a_handoff_is_unresolved_until_a_receipt_is_found`, `unavailable_is_not_refused`.
