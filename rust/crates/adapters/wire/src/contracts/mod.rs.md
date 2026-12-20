<!-- Src Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contracts module surface and declared child composition, including `canonicalization_contract.rs`, `compatibility_contract.rs`, `conformance_contract.rs`, `decoding_contract.rs`, `encoding_contract.rs`, `representation_contract.rs`, `resource_contract.rs`, `schema_contract.rs`, `streaming_contract.rs`, `validation_contract.rs`, `wire_contract.rs`. The pinned owner design declares `src/contracts/mod.rs` at line 531.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Preserve schema version and semantic owner; encoding or decoding never grants permission or acknowledges owner effects. Unknown required editions fail explicitly. Expose only the mapped local interfaces: `canonicalization_contract.rs`, `compatibility_contract.rs`, `conformance_contract.rs`, `decoding_contract.rs`, `encoding_contract.rs`, `representation_contract.rs`, `resource_contract.rs`, `schema_contract.rs`, `streaming_contract.rs`, `validation_contract.rs`, `wire_contract.rs`. Importing starts neither processing nor financial effects. Keep the previously verified interfaces `canonicalization_contract.rs`, `compatibility_contract.rs`, `conformance_contract.rs`, `decoding_contract.rs`, `encoding_contract.rs`, `representation_contract.rs`, `resource_contract.rs`, `schema_contract.rs`, `streaming_contract.rs`, `validation_contract.rs`, `wire_contract.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved contract and immutable source data
   ↓
Src Contracts composition boundary
   ↓
Wire envelope and owning API adapter
~~~

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `InvalidEnvelope`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `edition`, `scope_ref`, `operation_id`, `message_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An unsupported required schema returns its typed incompatibility without a side effect or a misleading successful response. Exercise the composition with the verified neighboring interfaces `canonicalization_contract.rs`, `compatibility_contract.rs`, `conformance_contract.rs`, `decoding_contract.rs`, `encoding_contract.rs`, `representation_contract.rs`, `resource_contract.rs`, `schema_contract.rs`, `streaming_contract.rs`, `validation_contract.rs`, `wire_contract.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
