<!-- Src Configuration Profiles composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src configuration profiles module surface and declared child composition, including `conflict_profile.rs`, `consistency_profile.rs`, `replication_profile.rs`, `resource_profile.rs`, `transport_profile.rs`. The pinned owner design declares `src/configuration/profiles/mod.rs` at line 2412.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. Expose only these mapped local interfaces: `conflict_profile.rs`, `consistency_profile.rs`, `replication_profile.rs`, `resource_profile.rs`, `transport_profile.rs`. Importing the module changes no authority or durable state. Keep the previously verified interfaces `conflict_profile.rs`, `consistency_profile.rs`, `replication_profile.rs`, `resource_profile.rs`, `transport_profile.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved Book protocol edition and scoped peer declaration
   ↓
Src Configuration Profiles composition boundary
   ↓
sync session admission
~~~

# Scalability

No semantic limit is imposed on eligible configuration / profiles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An older peer understands transport but not protected operation outcomes. Preserve drafts and refuse promotion to posted; ordinary compatibility stays explicitly labeled. Exercise the composition with the verified neighboring interfaces `conflict_profile.rs`, `consistency_profile.rs`, `replication_profile.rs`, `resource_profile.rs`, `transport_profile.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
