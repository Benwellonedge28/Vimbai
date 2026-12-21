<!-- Synchronisation binding / replica reference binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the replica reference binding contract for Wire `synchronisation_binding`. The planned target `src/synchronisation_binding/replica_reference_binding.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 2295.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting. No protected effect is executed here.

# Invariants

Separate received, accepted, durable storage, owner application and posting. Retry ownership belongs to owning service; deterministic wire response preserves unresolved status. For replica reference binding, bind the synchronisation binding record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command. A versioned encoding or recorded status is not transport, authorization, delivery, or proof of an owner side effect.

# Integration

~~~text
owned operation evidence and qualified typed response
   ↓
Synchronisation binding / replica reference binding
   ↓
request lifecycle and authorized readers
~~~

# Scalability

No semantic limit is imposed on eligible replica reference binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EffectUnknown`, `EditionStale`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `state_kind`, `owner_effect_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/synchronisation_binding/replica_reference_binding.rs, use an isolated fixture for this contract: For replica reference binding, bind the synchronisation binding record to approved scope, version and original evidence. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
