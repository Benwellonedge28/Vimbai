# Ownership

This file owns the migration / historical extraction module surface contract for Multimodal `migration/historical_extraction`. The planned target `src/migration/historical_extraction/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1667.

Exact repository placement verified against pinned master line 1667; planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. Expose only the mapped local interfaces: `accounts.rs`, `assets.rs`, `balances.rs`, `customers.rs`, `suppliers.rs`, `transactions.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose stored draft metadata for accounts, transactions, balances, customers, suppliers and assets independently, preserving original source revision and not activating any migration or financial write.

# Integration

```text
durable capture checkpoint and scoped historical evidence
   ↓
migration / historical extraction module surface
   ↓
recoverable capture and verification review
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible migration / historical extraction module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic legacy account and asset use an equal displayed reference; retain distinct family and source IDs and no actual migrated result.

Apply [M06](../../../MULTIMODAL-ACCEPTANCE-173.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
