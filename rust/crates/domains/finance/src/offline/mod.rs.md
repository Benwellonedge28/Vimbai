# Ownership

This file owns the offline module surface contract for Finance `offline`. The planned target `src/offline/mod.rs` appears in the [pinned master](../../FINANCE-DESIGN.md) at source line 1900.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Scoped original identity governs restore and retry; an older replica cannot replace observed inputs, resume a rejected write, or inherit authorization. Expose only the mapped local interfaces: `authoritative_confirmation.rs`, `capability_binding.rs`, `deferred_operation.rs`, `local_financial_snapshot.rs`, `local_planning.rs`, `local_scenario.rs`, `provisional_decision.rs`, `stale_evidence.rs`, `synchronisation_binding.rs`. Importing the module makes no provider call and records no financial effect.

Offline estimates preserve the original observation revision and remain provisional until independently confirmed.

# Integration

```text
versioned source and durable operation checkpoints
   ↓
offline module surface
   ↓
safe replay and migration owners
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_operation_id`, `writer_epoch`, `scope_ref`, `resume_cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A local scenario at revision 3 reopened after observation revision 4 remains identified as provisional revision 3.

Apply [F06](../../FINANCE-ACCEPTANCE-166.md#f06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
