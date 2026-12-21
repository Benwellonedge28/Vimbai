<!-- Wire stream representation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the stream representation binding contract for Wire `gateway_binding`. The planned target `src/gateway_binding/stream_representation_binding.rs` appears in the pinned master at source line 2526.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Separate received, accepted, durable storage, owner application and posting. Retry ownership belongs to owning service; deterministic wire response preserves unresolved status. For stream representation binding, qualify declared version, type and configured input budget before materialization. Follow the approved codec, preserve unsupported states, and never accept partial capture as complete.

# Integration

~~~text
owned operation evidence and qualified typed response
   ↓
Wire stream representation binding
   ↓
request lifecycle and authorized readers
~~~

# Scalability

No semantic limit is imposed on eligible stream representation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EffectUnknown`, `EditionStale`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `state_kind`, `owner_effect_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Lost reply after commit: resolve using original ID and authorized owner reference; no new posting or inferred failure from transport timeout. Separately verify this stream representation binding read model reports unavailable rather than making an unqualified owner result appear complete.
