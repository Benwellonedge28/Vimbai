## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: older editions are held side by side, and assignments carry a `Period`.

<!-- Classification historical resolution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical resolution contract for Classification `historical`. The planned target `src/historical/historical_resolution.rs` appears in the pinned master at source line 750.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Historical reports keep original definitions. Local extensions cannot silently change a shared canonical code or apply outside their declared scope. For historical resolution, distinguish effective dates, publication time and knowledge cutoff. Preserve old records and link successor editions; never silently recompute a historic output.

# Integration

~~~text
versioned scheme definitions and permitted local extensions
   ↓
Classification historical resolution contract
   ↓
historical reports and scoped profile views
~~~

# Scalability

No semantic limit is imposed on eligible historical resolution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EditionUnavailable`, `ExtensionOutOfScope`, `ConflictingEffectiveInterval`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_edition`, `effective_interval`, `recorded_at`, `local_extension_id`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** After a local rename, historic reports continue using the old approved edition; another tenant still sees unchanged canonical terms. Verify the historical resolution result tracks its own scoped evidence; an unavailable owner result stays unresolved.
