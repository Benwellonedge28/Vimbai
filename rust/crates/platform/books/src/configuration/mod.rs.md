# configuration/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares `figures`, `revisions` and `settings`. The other files of this folder are not built yet.

<!-- Src Configuration composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src configuration module surface and declared child composition, including `compatibility.rs`, `defaults.rs`, `inheritance.rs`, `overrides.rs`, `preferences.rs`, `resolution.rs`, `revisions.rs`, `settings.rs`, `validation.rs`. The pinned owner design declares `src/configuration/mod.rs` at line 570.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. Expose only these mapped local interfaces: `compatibility.rs`, `defaults.rs`, `inheritance.rs`, `overrides.rs`, `preferences.rs`, `resolution.rs`, `revisions.rs`, `settings.rs`, `validation.rs`. Importing the module changes no authority or durable state. Keep the previously verified interfaces `compatibility.rs`, `defaults.rs`, `inheritance.rs`, `overrides.rs`, `preferences.rs`, `resolution.rs`, `revisions.rs`, `settings.rs`, `validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized Book creation context and profile catalogue
   ↓
Src Configuration composition boundary
   ↓
Book registry and consuming applications
~~~

# Scalability

No semantic limit is imposed on eligible configuration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `LegacyMappingAmbiguous`, `CapabilityUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `book_type_id`, `profile_edition`, `legacy_tier`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Create fixtures for all six launch profiles. Keep Hustle separate from Sole Trader; legacy Business with ambiguous intent stays unresolved, and legacy Nonprofit is preserved instead of relabelled. Exercise the composition with the verified neighboring interfaces `compatibility.rs`, `defaults.rs`, `inheritance.rs`, `overrides.rs`, `preferences.rs`, `resolution.rs`, `revisions.rs`, `settings.rs`, `validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
