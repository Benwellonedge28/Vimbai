<!-- Stream coordination; planned design only, no implementation claimed. -->

# Ownership

This file owns the stream coordination contract for Gateway `concurrency`. The pinned owner design declares `src/concurrency/stream_coordination.rs` at line 1813.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Concurrent stream observations preserve scope, known prefix and per-stream pending ranges. Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. For stream coordination, bind the concurrency interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

# Integration

~~~text
original scoped operation and verified effect status
   ↓
Stream coordination
   ↓
read-only outcome lookup and restart
~~~

# Scalability

No semantic limit is imposed on eligible stream coordination work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. Drop a response after durable journal commit. Original operation lookup returns the receipt, and the gateway does not submit a second financial write. Isolated module check: Drive two inert streams; only the first has a missing third item. Its result stays partial while the other can confirm full fixture coverage.
