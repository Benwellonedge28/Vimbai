<!-- Src Event Binding interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `event_causation_binding.rs`, `event_checkpoint_binding.rs`, `event_correlation_binding.rs`, `event_metadata_binding.rs`, `event_payload_binding.rs`, `event_representation_verification.rs`, `event_schema_binding.rs`, `event_sequence_binding.rs`, `event_type_binding.rs`. The pinned owner design declares `src/event_binding/mod.rs` at line 2251.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. Expose only the mapped local interfaces: `event_causation_binding.rs`, `event_checkpoint_binding.rs`, `event_correlation_binding.rs`, `event_identity_binding.rs`, `event_metadata_binding.rs`, `event_payload_binding.rs`, `event_representation_verification.rs`, `event_schema_binding.rs`, `event_sequence_binding.rs`, `event_type_binding.rs`. Importing starts neither processing nor financial effects. Verify the declared composition of these previously qualified child contracts: `event_causation_binding.rs`, `event_checkpoint_binding.rs`, `event_correlation_binding.rs`, `event_metadata_binding.rs`, `event_payload_binding.rs`, `event_representation_verification.rs`, `event_schema_binding.rs`, `event_sequence_binding.rs`, `event_type_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned owner facts and isolated fixture inputs
   ↓
Src Event Binding interface composition
   ↓
registered interoperable and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible event binding module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An event subscriber acknowledges delivery but no independent application evidence exists. Wire reports delivered-to-transport and not applied, without a duplicate issue. For this module, compare closure over `event_causation_binding.rs`, `event_checkpoint_binding.rs`, `event_correlation_binding.rs`, `event_metadata_binding.rs`, `event_payload_binding.rs`, `event_representation_verification.rs`, `event_schema_binding.rs`, `event_sequence_binding.rs`, `event_type_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
