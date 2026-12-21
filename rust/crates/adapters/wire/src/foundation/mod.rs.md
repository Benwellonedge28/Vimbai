<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `contract_reference.rs`, `decoding_context.rs`, `encoding_context.rs`, `format_reference.rs`, `invariants.rs`, `message_identity.rs`, `profile_reference.rs`, `representation_revision.rs`, `schema_reference.rs`, `validation_context.rs`, `wire_identity.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 509.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Preserve schema version and semantic owner; encoding or decoding never grants permission or acknowledges owner effects. Unknown required editions fail explicitly. Expose only the mapped local interfaces: `contract_reference.rs`, `decoding_context.rs`, `encoding_context.rs`, `format_reference.rs`, `invariants.rs`, `message_identity.rs`, `profile_reference.rs`, `representation_revision.rs`, `schema_reference.rs`, `validation_context.rs`, `wire_identity.rs`. Importing starts neither processing nor financial effects. Keep the previously verified interfaces `contract_reference.rs`, `decoding_context.rs`, `encoding_context.rs`, `format_reference.rs`, `invariants.rs`, `message_identity.rs`, `profile_reference.rs`, `representation_revision.rs`, `schema_reference.rs`, `validation_context.rs`, `wire_identity.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved contract and immutable source data
   ↓
Src Foundation composition boundary
   ↓
Wire envelope and owning API adapter
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedEdition`, `InvalidEnvelope`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_id`, `edition`, `scope_ref`, `operation_id`, `message_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An unsupported required schema returns its typed incompatibility without a side effect or a misleading successful response. Exercise the composition with the verified neighboring interfaces `contract_reference.rs`, `decoding_context.rs`, `encoding_context.rs`, `format_reference.rs`, `invariants.rs`, `message_identity.rs`, `profile_reference.rs`, `representation_revision.rs`, `schema_reference.rs`, `validation_context.rs`, `wire_identity.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
