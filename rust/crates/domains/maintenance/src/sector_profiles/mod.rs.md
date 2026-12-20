<!-- Src Sector Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named sector profiles module interfaces, including `profile_registry.rs`, `verification.rs`. The pinned owner design declares `src/sector_profiles/mod.rs` at line 2308.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose only agreed DTOs/read or submit ports from this namespace; keep backend selection and authority checks behind the boundary. Preserve sibling distinctions across `agriculture`, `applicability.rs`, `automotive`, `buildings`, `energy`, `healthcare`, `household`, `infrastructure`, `manufacturing`, `mining`, `profile_registry.rs`, `profile_requirements.rs`, `technology`, `telecommunications`, `transport`, `verification.rs`. A module import must not dispatch work or read stores. Scope every result to authorized tenant, Book and equipment where applicable; preserve the distinction between observed, proposed and qualified owner evidence. Expose each previously verified child interface only in its declared role: `profile_registry.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved sector profile owner and civilian asset catalog
   ↓
Src Sector Profiles module boundary
   ↓
maintenance profile selection and review
~~~

# Scalability

No semantic limit is imposed on valid records. Use seek pagination or a bounded per-call batch budget; continuation stays on the same authorized snapshot and does not convert partial results to complete ones.

# Determinism

Pin editions and the as-of cutoff explicitly; canonicalize by profile ID, effective range and edition rather than arrival order. Conflicting versions require explicit selection or rejection.

# Resource safety

Use safe Rust, checked arithmetic and caller-driven budgets; do not hold a store lock across external calls. Redact or omit unrelated evidence before crossing scopes. Cancellation after dispatch leaves an unresolved outcome until reconciled.

# Errors

Fail startup/registration on incompatible declared capability; optional absent provider is explicit Unsupported. A retry must not instantiate another owner or replay business effects.

# Serialization

Use a versioned representation carrying qualified profile ID, version, effective scope, evidence class and applicability status. Retain source identifiers and units without lossy coercion. Unknown schema majors fail closed; preserve prior published shapes via versioned adapters.

# Testing

**Proposed; NotRun.** Profile edition and Book scope. Evaluate authorized civilian equipment records under Personal, Household, Community, Hustle, Sole Trader and Company contexts through the same profile resolver. Missing or colliding edition is unresolved; profile selection does not add access, confer release or authorize work. Historical records continue to resolve the pinned edition. In a synthetic composition fixture, import each previously qualified child (`profile_registry.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
