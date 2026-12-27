# localisation/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Not built. The names are English. Other languages follow with the Internationalisation part, step 6 of phase P16.

<!-- Src Localisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `display_metadata.rs`, `formatting_policy.rs`, `locale_reference.rs`, `localised_name.rs`, `localised_symbol.rs`, `plural_forms.rs`. The pinned owner design declares `src/localisation/mod.rs` at line 849.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose visible names/candidates without rebinding stored unit identity. Preserve original input with explicit unresolved or ambiguous status. Export the declared local interfaces: `display_metadata.rs`, `formatting_policy.rs`, `locale_reference.rs`, `localised_name.rs`, `localised_symbol.rs`, `plural_forms.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `display_metadata.rs`, `formatting_policy.rs`, `locale_reference.rs`, `localised_name.rs`, `localised_symbol.rs`, `plural_forms.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Src Localisation interface composition
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid localisation public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Alias and edition (NotRun). Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. For this module, compare closure over `display_metadata.rs`, `formatting_policy.rs`, `locale_reference.rs`, `localised_name.rs`, `localised_symbol.rs`, `plural_forms.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
