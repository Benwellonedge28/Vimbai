<!-- Src Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contracts module surface and declared child composition, including `commands.rs`, `compatibility.rs`, `events.rs`, `posting_intent.rs`, `posting_receipt.rs`, `queries.rs`, `report_snapshot.rs`. The pinned owner design declares `src/contracts/mod.rs` at line 340.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Accounting owns recognition and journal intent, Ledger Core validates and Ledger Services supplies durable receipt. Query or command acknowledgement cannot qualify a statement value as posted. Prior compatibility stays versioned and errors distinguish unavailable from denied. Expose declared child interfaces: `commands.rs`, `compatibility.rs`, `events.rs`, `posting_intent.rs`, `posting_receipt.rs`, `queries.rs`, `report_snapshot.rs`. Importing them does not authorize a mutation. Keep the previously verified interfaces `commands.rs`, `compatibility.rs`, `events.rs`, `posting_intent.rs`, `posting_receipt.rs`, `queries.rs`, `report_snapshot.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized business commands and Ledger Services receipts
   ↓
Src Contracts composition boundary
   ↓
Accounting recognition and reporting
~~~

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnqualifiedSource`, `ReceiptMissing`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `PolicyEdition`, `SourceRefs`, `IntentRef`, `PostingReceipt`, `SnapshotId`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An intent is accepted but posting reply is lost. Lookup by original operation yields the same verified receipt once, or explicitly unresolved; no new intent or duplicate journal is allowed. Exercise the composition with the verified neighboring interfaces `commands.rs`, `compatibility.rs`, `events.rs`, `posting_intent.rs`, `posting_receipt.rs`, `queries.rs`, `report_snapshot.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.

## As built, 2027-01-02

Built in `contracts.rs`. Tested by `unavailable_is_not_denied`.
