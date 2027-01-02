<!-- Accounting posting intent contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the posting intent contract for Accounting `contracts`. The planned target `src/contracts/posting_intent.rs` appears in the pinned master at source line 344.

# Does not own

This file does not own budget availability, stock, contract authority, banking settlement, cost attribution formulas, access grants or independent proofs of ledger commitment; no external dispatch, physical control, or financial effect.

# Invariants

Accounting owns recognition and journal intent, Ledger Core validates and Ledger Services supplies durable receipt. Query or command acknowledgement cannot qualify a statement value as posted. Prior compatibility stays versioned and errors distinguish unavailable from denied. Keep posting intent attached to the named contracts record and its scoped validity; distinguish missing, requested, accepted and independently verified.

# Integration

~~~text
authorized business commands and Ledger Services receipts
   ↓
Accounting posting intent contract
   ↓
Accounting recognition and reporting
~~~

# Scalability

No semantic limit is imposed on eligible posting intent work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnqualifiedSource`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `PolicyEdition`, `SourceRefs`, `IntentRef`, `PostingReceipt`, `SnapshotId`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An intent is accepted but posting reply is lost. Lookup by original operation yields the same verified receipt once, or explicitly unresolved; no new intent or duplicate journal is allowed. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped posting intent evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.

## As built, 2027-01-02

Built in `contracts/posting_intent.rs`. Tested by `an_intent_must_balance`.
