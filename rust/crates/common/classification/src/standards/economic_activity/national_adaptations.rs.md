## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: no published scheme is bundled. Each one waits for its licence to be checked and its edition to be read in, an open question for the owner.

<!-- Classification national adaptations contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the national adaptations contract for Classification `standards/economic_activity`. The planned target `src/standards/economic_activity/national_adaptations.rs` appears in the pinned master at source line 642.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Historical reports keep original definitions. Local extensions cannot silently change a shared canonical code or apply outside their declared scope. For national adaptations, bind approved publisher or competent owner, scope, effective interval and evidence. Publication alone creates no legal, commercial or reporting permission.

# Integration

~~~text
versioned scheme definitions and permitted local extensions
   ↓
Classification national adaptations contract
   ↓
historical reports and scoped profile views
~~~

# Scalability

No semantic limit is imposed on eligible national adaptations work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EditionUnavailable`, `ExtensionOutOfScope`, `ConflictingEffectiveInterval`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_edition`, `effective_interval`, `recorded_at`, `local_extension_id`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** After a local rename, historic reports continue using the old approved edition; another tenant still sees unchanged canonical terms. Verify the national adaptations result tracks its own scoped evidence; an unavailable owner result stays unresolved.
