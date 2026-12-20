<!-- Src Registry module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named registry module interfaces, including `compatibility.rs`, `definition_descriptor.rs`, `definition_namespace.rs`, `definition_registry.rs`, `definition_version.rs`, `registration.rs`, `resolution.rs`, `retirement.rs`, `validation.rs`. The pinned owner design declares `src/registry/mod.rs` at line 378.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Catalogue owns descriptive offerings, not stock or contract state. Identity is stable across revised display labels; a code/alias is contextual. Planned, draft, active and retired are separate; deactivation does not rewrite existing quotes or inventory records. Expose these mapped children: `compatibility.rs`, `definition_descriptor.rs`, `definition_namespace.rs`, `definition_registry.rs`, `definition_version.rs`, `registration.rs`, `resolution.rs`, `retirement.rs`, `validation.rs`. Module load is inert and cannot alter stock, offer or approval. Expose each previously verified child interface only in its declared role: `compatibility.rs`, `definition_descriptor.rs`, `definition_namespace.rs`, `definition_registry.rs`, `definition_version.rs`, `registration.rs`, `resolution.rs`, `retirement.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized scope and qualified product/service identities
   ↓
Src Registry module boundary
   ↓
versioned catalogue and consumers
~~~

# Scalability

No semantic limit is imposed on eligible registry module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `IdentityConflict`, `ScopeMismatch`, `UnknownEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CatalogueId`, `OfferingId`, `Scope`, `Kind`, `OwnerRef`, `ExternalAlias`, `Edition`, `EffectivePeriod`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Renaming an offering retains the original ID and quote links. The same alias used by another authorized Catalogue cannot bind that entry by label. In a synthetic composition fixture, import each previously qualified child (`compatibility.rs`, `definition_descriptor.rs`, `definition_namespace.rs`, `definition_registry.rs`, `definition_version.rs`, `registration.rs`, `resolution.rs`, `retirement.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
