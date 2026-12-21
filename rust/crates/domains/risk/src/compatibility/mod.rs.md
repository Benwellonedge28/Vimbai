<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `deprecation_policy.rs`, `legacy_storage_mapping.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 1117.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve evidence links and historical treatment decisions through migration. Restoring projection data does not grant access; repeated operations resolve by original scoped ID. Expose the mapped local interfaces: `deprecation_policy.rs`, `legacy_requests.rs`, `legacy_responses.rs`, `legacy_service_exports.rs`, `legacy_storage_mapping.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `deprecation_policy.rs`, `legacy_storage_mapping.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned risk snapshots and approved migration decisions
   ↓
Src Compatibility interface composition
   ↓
safe restart and cutover owners
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `StaleSource`, `CommitUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `source_id`, `target_id`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Equal risk counts with swapped evidence fail cutover. A lost acknowledgement after durable treatment record creation does not produce a second treatment entry. For this module, compare closure over `deprecation_policy.rs`, `legacy_storage_mapping.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
