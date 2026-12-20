<!-- Src Versioning Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `current_revision_map.rs`, `revision_plan.rs`, `revision_validation.rs`. The pinned owner design declares `src/versioning/planning/mod.rs` at line 1230.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Version negotiation is scoped capability agreement, not write authority. Unsupported mandatory semantics or conflicting profile encodings remain unresolved. Expose only these mapped local interfaces: `current_revision_map.rs`, `revision_plan.rs`, `revision_validation.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `current_revision_map.rs`, `revision_plan.rs`, `revision_validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved Book protocol edition and scoped peer declaration
   ↓
Src Versioning Planning module boundary
   ↓
sync session admission
~~~

# Scalability

No semantic limit is imposed on eligible versioning / planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProtocolUnsupported`, `ScopeMismatch`, `FeatureNotNegotiated`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `protocol_edition`, `device_ref`, `capability_set`, `scope_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An older peer understands transport but not protected operation outcomes. Preserve drafts and refuse promotion to posted; ordinary compatibility stays explicitly labeled. In a synthetic composition fixture, import each previously qualified child (`current_revision_map.rs`, `revision_plan.rs`, `revision_validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
