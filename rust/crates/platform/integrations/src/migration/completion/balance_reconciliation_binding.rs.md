<!-- Migration / balance reconciliation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the balance reconciliation binding contract for Integrations `migration/completion`. The planned target `src/migration/completion/balance_reconciliation_binding.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1651.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines. No protected effect is executed here.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. For balance reconciliation binding, record the migration / completion fact with effective scope and source edition. A request or transport result cannot advance independent business state. This is a read-only interpretation of recorded adapter metadata. It starts no transport, request, callback, schedule, download, or externally applied operation.

# Integration

~~~text
scoped transfer cursor and durable checkpoint
   ↓
Migration / balance reconciliation binding
   ↓
same-scope resume and migration review
~~~

# Scalability

No semantic limit is imposed on eligible balance reconciliation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/migration/completion/balance_reconciliation_binding.rs, use an isolated fixture for this contract: For balance reconciliation binding, record the migration / completion fact with effective scope and source edition. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
