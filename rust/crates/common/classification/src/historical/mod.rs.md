## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: older editions are held side by side, and assignments carry a `Period`.

<!-- Src Historical module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named historical module interfaces, including `effective_period.rs`, `historical_code.rs`, `historical_concept.rs`, `historical_mapping.rs`, `historical_resolution.rs`, `historical_scheme.rs`, `knowledge_time.rs`, `revision_history.rs`. The pinned owner design declares `src/historical/mod.rs` at line 742.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Historical reports keep original definitions. Local extensions cannot silently change a shared canonical code or apply outside their declared scope. Expose only the applicable mapped interfaces: `effective_period.rs`, `historical_code.rs`, `historical_concept.rs`, `historical_mapping.rs`, `historical_resolution.rs`, `historical_scheme.rs`, `knowledge_time.rs`, `revision_history.rs`. Importing a module does not adopt a rule or change canonical records. Expose each previously verified child interface only in its declared role: `effective_period.rs`, `historical_code.rs`, `historical_concept.rs`, `historical_mapping.rs`, `historical_resolution.rs`, `historical_scheme.rs`, `knowledge_time.rs`, `revision_history.rs`. Importing the group dispatches no work.

# Integration

~~~text
versioned scheme definitions and permitted local extensions
   ↓
Src Historical module boundary
   ↓
historical reports and scoped profile views
~~~

# Scalability

No semantic limit is imposed on eligible historical module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EditionUnavailable`, `ExtensionOutOfScope`, `ConflictingEffectiveInterval`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_edition`, `effective_interval`, `recorded_at`, `local_extension_id`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After a local rename, historic reports continue using the old approved edition; another tenant still sees unchanged canonical terms. In a synthetic composition fixture, import each previously qualified child (`effective_period.rs`, `historical_code.rs`, `historical_concept.rs`, `historical_mapping.rs`, `historical_resolution.rs`, `historical_scheme.rs`, `knowledge_time.rs`, `revision_history.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
