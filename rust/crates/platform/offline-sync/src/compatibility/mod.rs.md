<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `deprecation.rs`, `legacy_conflict_exports.rs`, `legacy_metadata_contract.rs`, `legacy_pull_response.rs`, `legacy_push_request.rs`, `legacy_push_response.rs`, `legacy_record_mapping.rs`, `legacy_sync_exports.rs`, `protocol_compatibility.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 2542.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. Expose only these mapped local interfaces: `deprecation.rs`, `legacy_conflict_exports.rs`, `legacy_metadata_contract.rs`, `legacy_pull_response.rs`, `legacy_push_request.rs`, `legacy_push_response.rs`, `legacy_record_mapping.rs`, `legacy_sync_exports.rs`, `protocol_compatibility.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `deprecation.rs`, `legacy_conflict_exports.rs`, `legacy_metadata_contract.rs`, `legacy_pull_response.rs`, `legacy_push_request.rs`, `legacy_push_response.rs`, `legacy_record_mapping.rs`, `legacy_sync_exports.rs`, `protocol_compatibility.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved Book protocol edition and scoped peer declaration
   ↓
Src Compatibility interface composition
   ↓
sync session admission
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An older peer understands transport but not protected operation outcomes. Preserve drafts and refuse promotion to posted; ordinary compatibility stays explicitly labeled. For this module, compare closure over `deprecation.rs`, `legacy_conflict_exports.rs`, `legacy_metadata_contract.rs`, `legacy_pull_response.rs`, `legacy_push_request.rs`, `legacy_push_response.rs`, `legacy_record_mapping.rs`, `legacy_sync_exports.rs`, `protocol_compatibility.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
