<!-- Src Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named profiles module interfaces, including `dependency_validation.rs`, `effective_profile.rs`, `loader.rs`, `profile_reference.rs`, `resolver.rs`, `validation.rs`. The pinned owner design declares `src/profiles/mod.rs` at line 746.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Node start, ready dependencies and current writer authority are separate. First run cannot silently initialize over an existing Book or assume a full runtime profile. Expose the mapped local interfaces: `activation.rs`, `dependency_validation.rs`, `effective_profile.rs`, `loader.rs`, `profile_reference.rs`, `resolver.rs`, `transition.rs`, `validation.rs`. Loading a module does not activate permissions or change durable state. Expose each previously verified child interface only in its declared role: `dependency_validation.rs`, `effective_profile.rs`, `loader.rs`, `profile_reference.rs`, `resolver.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved profile configuration and local runtime context
   ↓
Src Profiles module boundary
   ↓
scoped ready state and API composition
~~~

# Scalability

No semantic limit is imposed on eligible profiles module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnsupported`, `StoreUnavailable`, `AuthorityUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instance_id`, `profile_edition`, `activated_store_id`, `capability_ref`, `readiness_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A restored directory opens without a ready owner store. Runtime reports staged or unavailable, and does not replace it with an empty Book. In a synthetic composition fixture, import each previously qualified child (`dependency_validation.rs`, `effective_profile.rs`, `loader.rs`, `profile_reference.rs`, `resolver.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
