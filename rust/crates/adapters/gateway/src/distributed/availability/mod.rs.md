<!-- Src Distributed Availability interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `availability_verification.rs`, `draining_binding.rs`, `failover_binding.rs`, `load_distribution_binding.rs`. The pinned owner design declares `src/distributed/availability/mod.rs` at line 1854.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Retry rule belongs to original operation owner; preserve unknown after lost reply. Offline draft, transport acceptance, storage and actual posting remain independent. Expose only the mapped local interfaces: `availability_verification.rs`, `draining_binding.rs`, `failover_binding.rs`, `load_distribution_binding.rs`. Importing creates no permission, network action or configuration mutation. Verify the declared composition of these previously qualified child contracts: `availability_verification.rs`, `draining_binding.rs`, `failover_binding.rs`, `load_distribution_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and verified effect status
   ↓
Src Distributed Availability interface composition
   ↓
read-only outcome lookup and restart
~~~

# Scalability

No semantic limit is imposed on eligible distributed / availability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `StaleWriter`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `scope_ref`, `owner_receipt_ref`, `request_revision`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Drop a response after durable journal commit. Original operation lookup returns the receipt, and the gateway does not submit a second financial write. For this module, compare closure over `availability_verification.rs`, `draining_binding.rs`, `failover_binding.rs`, `load_distribution_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
