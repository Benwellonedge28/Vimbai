## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: labels carry their language in `concepts/concept.rs`.

<!-- Src Localisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `fallback.rs`, `language_reference.rs`, `regional_terminology.rs`, `synonym.rs`, `translated_definition.rs`, `translated_label.rs`, `translation_provenance.rs`, `transliteration.rs`. The pinned owner design declares `src/localisation/mod.rs` at line 753.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Historical reports keep original definitions. Local extensions cannot silently change a shared canonical code or apply outside their declared scope. Expose only the applicable mapped interfaces: `fallback.rs`, `language_reference.rs`, `regional_terminology.rs`, `synonym.rs`, `translated_definition.rs`, `translated_label.rs`, `translation_provenance.rs`, `transliteration.rs`. Importing a module does not adopt a rule or change canonical records. Verify the declared composition of these previously qualified child contracts: `fallback.rs`, `language_reference.rs`, `regional_terminology.rs`, `synonym.rs`, `translated_definition.rs`, `translated_label.rs`, `translation_provenance.rs`, `transliteration.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned scheme definitions and permitted local extensions
   ↓
Src Localisation interface composition
   ↓
historical reports and scoped profile views
~~~

# Scalability

No semantic limit is imposed on eligible localisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EditionUnavailable`, `ExtensionOutOfScope`, `ConflictingEffectiveInterval`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_edition`, `effective_interval`, `recorded_at`, `local_extension_id`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. After a local rename, historic reports continue using the old approved edition; another tenant still sees unchanged canonical terms. For this module, compare closure over `fallback.rs`, `language_reference.rs`, `regional_terminology.rs`, `synonym.rs`, `translated_definition.rs`, `translated_label.rs`, `translation_provenance.rs`, `transliteration.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
