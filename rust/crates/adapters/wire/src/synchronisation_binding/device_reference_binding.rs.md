<!-- Device Reference Binding scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the device reference binding contract for Wire `synchronisation_binding`. The pinned owner design declares `src/synchronisation_binding/device_reference_binding.rs` at line 2296.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting.

# Invariants

Separate received, accepted, durable storage, owner application and posting. Retry ownership belongs to owning service; deterministic wire response preserves unresolved status. For device reference binding, bind the synchronisation binding record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
owned operation evidence and qualified typed response
   ↓
Device Reference Binding scoped contract
   ↓
request lifecycle and authorized readers
~~~

# Scalability

No semantic limit is imposed on eligible device reference binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EffectUnknown`, `EditionStale`, `DuplicateConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `scope_ref`, `state_kind`, `owner_effect_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Lost reply after commit: resolve using original ID and authorized owner reference; no new posting or inferred failure from transport timeout. File-specific observation to verify: For device reference binding, bind the synchronisation binding record to approved scope, version and original evidence. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
