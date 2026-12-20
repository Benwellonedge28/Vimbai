<!-- Compatibility / legacy statistics contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy statistics contract contract for Cache `compatibility`. The planned target `src/compatibility/legacy_statistics_contract.rs` appears in the [pinned master](../../CACHE-DESIGN.md) at source line 2922.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected action is initiated here.

# Invariants

Restored caches are disposable and may remain cold; never reapply them as source state. Do not merge identities by labels or renew freshness without owner evidence. For legacy statistics contract, preserve precise evidence ownership and scope, and sanitize observations. Validation of metadata or a derived hit cannot substitute for a complete owner result. An authorized authoritative lookup is independent of a cache result. Stale, absent, unknown and verified zero are distinct states.

# Integration

~~~text
verified cache snapshot and original source references
   ↓
Compatibility / legacy statistics contract
   ↓
restart, migration and scoped read-through
~~~

# Scalability

No semantic limit is imposed on eligible legacy statistics contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SnapshotStale`, `CompatibilityMismatch`, `RestoreUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `checkpoint_revision`, `source_revision`, `original_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For legacy statistics contract, preserve precise evidence ownership and scope, and sanitize observations. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.
