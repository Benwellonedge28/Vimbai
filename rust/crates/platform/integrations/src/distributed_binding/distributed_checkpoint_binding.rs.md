<!-- Integrations distributed checkpoint binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed checkpoint binding contract for Integrations `distributed_binding`. The planned target `src/distributed_binding/distributed_checkpoint_binding.rs` appears in the pinned master at source line 1922.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. For distributed checkpoint binding, resolve the original scoped identity and durable checkpoint. Preserve unresolved outcomes; never infer failure or success after a lost reply.

# Integration

~~~text
scoped transfer cursor and durable checkpoint
   ↓
Integrations distributed checkpoint binding
   ↓
same-scope resume and migration review
~~~

# Scalability

No semantic limit is imposed on eligible distributed checkpoint binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A stream loses its reply after page two. Resume at the next unconfirmed range using original identity; repeated page two adds no records, and switched Book scope is rejected. Separately verify this distributed checkpoint binding read model reports unavailable rather than making an unqualified owner result appear complete.
