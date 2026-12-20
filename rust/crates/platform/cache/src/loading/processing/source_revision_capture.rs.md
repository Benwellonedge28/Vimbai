<!-- Loading / source revision capture; planned design only, no implementation claimed. -->

# Ownership

This file owns the source revision capture contract for Cache `loading/processing`. The planned target `src/loading/processing/source_revision_capture.rs` appears in the [pinned master](../../../CACHE-DESIGN.md) at source line 1323.

# Does not own

This file does not own source records, Book permissions, Accounting values, subscription decisions, reference semantics, business commits or authority grants. No protected effect is executed here.

# Invariants

Use configuration for workload capacity; isolate pressure and coalesce only semantically identical authorized loads. Eviction does not delete owner data or affect ledger semantics. For source revision capture, carry edition or generation, the effective and observed cutoffs and the applicable policy. A late or expired value cannot silently replace the eligible revision. A derived cache record is never source authority; absent, stale, or unknown do not mean verified zero.

# Integration

~~~text
authorized workload estimates and runtime budget
   ↓
Loading / source revision capture
   ↓
bounded cache loader and durable fallback
~~~

# Scalability

No semantic limit is imposed on eligible source revision capture work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BudgetExceeded`, `CoalescingScopeMismatch`, `LoadCancelled`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `work_id`, `scope_ref`, `budget_edition`, `load_state`, `eviction_reason`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/loading/processing/source_revision_capture.rs, use an isolated fixture for this contract: For source revision capture, carry edition or generation, the effective and observed cutoffs and the applicable policy. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
