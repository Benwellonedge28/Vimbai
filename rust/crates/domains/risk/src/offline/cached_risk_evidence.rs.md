<!-- Risk cached risk evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the cached risk evidence contract for Risk `offline`. The planned target `src/offline/cached_risk_evidence.rs` appears in the pinned master at source line 1092.

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Preserve evidence links and historical treatment decisions through migration. Restoring projection data does not grant access; repeated operations resolve by original scoped ID. For cached risk evidence, check current audience and full evidence edition. Keep simulated, incomplete, approved and verified distinct; each owning service confirms its own effect.

# Integration

~~~text
versioned risk snapshots and approved migration decisions
   ↓
Risk cached risk evidence contract
   ↓
safe restart and cutover owners
~~~

# Scalability

No semantic limit is imposed on eligible cached risk evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleSource`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `source_id`, `target_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Equal risk counts with swapped evidence fail cutover. A lost acknowledgement after durable treatment record creation does not produce a second treatment entry. Verify the cached risk evidence result tracks its own scoped evidence; an unavailable owner result stays unresolved.
