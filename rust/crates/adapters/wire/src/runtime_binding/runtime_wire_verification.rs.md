<!-- Wire runtime wire verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the runtime wire verification contract for Wire `runtime_binding`. The planned target `src/runtime_binding/runtime_wire_verification.rs` appears in the pinned master at source line 2609.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Separate received, accepted, durable storage, owner application and posting. Retry ownership belongs to owning service; deterministic wire response preserves unresolved status. For runtime wire verification, preserve exact serialized type and version with explicit units or time basis. Missing, null, invalid and verified zero must be represented separately.

# Integration

~~~text
owned operation evidence and qualified typed response
   ↓
Wire runtime wire verification
   ↓
request lifecycle and authorized readers
~~~

# Scalability

No semantic limit is imposed on eligible runtime wire verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EffectUnknown`, `EditionStale`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `state_kind`, `owner_effect_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Lost reply after commit: resolve using original ID and authorized owner reference; no new posting or inferred failure from transport timeout. Separately verify this runtime wire verification read model reports unavailable rather than making an unqualified owner result appear complete.
