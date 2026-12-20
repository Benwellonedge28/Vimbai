<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `cache_identity.rs`, `entry_identity.rs`, `generation.rs`, `identifiers.rs`, `invariants.rs`, `namespace_identity.rs`, `partition_identity.rs`, `provenance.rs`, `revision.rs`, `scope.rs`, `time.rs`, `weight.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 380.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

A cache is a derived copy, never authoritative evidence. Cache miss, expired, unavailable, negative result and valid null remain distinct; backend substitution cannot change this contract. Expose the mapped local interfaces: `cache_identity.rs`, `entry_identity.rs`, `generation.rs`, `identifiers.rs`, `invariants.rs`, `namespace_identity.rs`, `partition_identity.rs`, `provenance.rs`, `revision.rs`, `scope.rs`, `time.rs`, `weight.rs`. Importing the module performs no cache population, authoritative write or reference activation. Keep the previously verified interfaces `cache_identity.rs`, `entry_identity.rs`, `generation.rs`, `identifiers.rs`, `invariants.rs`, `namespace_identity.rs`, `partition_identity.rs`, `provenance.rs`, `revision.rs`, `scope.rs`, `time.rs`, `weight.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
owning source response and approved cache policy
   ↓
Src Foundation composition boundary
   ↓
scoped acceleration consumer
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BackendUnavailable`, `PolicyUnknown`, `EntryUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `namespace_id`, `policy_edition`, `source_revision`, `value_kind`, `backend_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Disable shared cache during a report lookup. A supported authoritative path still produces the same result; cache unavailability is not a zero balance. Exercise the composition with the verified neighboring interfaces `cache_identity.rs`, `entry_identity.rs`, `generation.rs`, `identifiers.rs`, `invariants.rs`, `namespace_identity.rs`, `partition_identity.rs`, `provenance.rs`, `revision.rs`, `scope.rs`, `time.rs`, `weight.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
