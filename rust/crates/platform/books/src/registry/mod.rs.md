<!-- Src Registry module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named registry module interfaces, including `activation.rs`, `compatibility.rs`, `definitions.rs`, `dependencies.rs`, `deprecation.rs`, `discovery.rs`, `migration.rs`, `namespaces.rs`, `registration.rs`, `resolution.rs`, `validation.rs`, `versioning.rs`. The pinned owner design declares `src/registry/mod.rs` at line 423.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. Expose only these mapped local interfaces: `activation.rs`, `compatibility.rs`, `definitions.rs`, `dependencies.rs`, `deprecation.rs`, `discovery.rs`, `migration.rs`, `namespaces.rs`, `registration.rs`, `resolution.rs`, `validation.rs`, `versioning.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `activation.rs`, `compatibility.rs`, `definitions.rs`, `dependencies.rs`, `deprecation.rs`, `discovery.rs`, `migration.rs`, `namespaces.rs`, `registration.rs`, `resolution.rs`, `validation.rs`, `versioning.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized Book creation context and profile catalogue
   ↓
Src Registry module boundary
   ↓
Book registry and consuming applications
~~~

# Scalability

No semantic limit is imposed on eligible registry module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `LegacyMappingAmbiguous`, `CapabilityUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `book_type_id`, `profile_edition`, `legacy_tier`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Create fixtures for all six launch profiles. Keep Hustle separate from Sole Trader; legacy Business with ambiguous intent stays unresolved, and legacy Nonprofit is preserved instead of relabelled. In a synthetic composition fixture, import each previously qualified child (`activation.rs`, `compatibility.rs`, `definitions.rs`, `dependencies.rs`, `deprecation.rs`, `discovery.rs`, `migration.rs`, `namespaces.rs`, `registration.rs`, `resolution.rs`, `validation.rs`, `versioning.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

## As built, 2027-01-02

Built in `mod.rs`.
