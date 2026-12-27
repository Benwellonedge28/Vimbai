# identity/mod.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Declares the files of this folder. It holds no logic.

<!-- Src Identity interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `canonical_identity.rs`, `collision.rs`, `definition_id.rs`, `dimension_id.rs`, `external_identifier.rs`, `identity_resolution.rs`, `namespace.rs`, `quantity_kind_id.rs`, `system_id.rs`, `unit_id.rs`. The pinned owner design declares `src/identity/mod.rs` at line 372.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Treat a symbol as a scoped alias, not a unit ID. Qualify by registry and definition revision before equality or reference resolution. Export the declared local interfaces: `canonical_identity.rs`, `collision.rs`, `definition_id.rs`, `dimension_id.rs`, `external_identifier.rs`, `identity_resolution.rs`, `namespace.rs`, `quantity_kind_id.rs`, `system_id.rs`, `unit_id.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `canonical_identity.rs`, `collision.rs`, `definition_id.rs`, `dimension_id.rs`, `external_identifier.rs`, `identity_resolution.rs`, `namespace.rs`, `quantity_kind_id.rs`, `system_id.rs`, `unit_id.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
versioned unit registry or legacy inputs
   ↓
Src Identity interface composition
   ↓
unit and alias resolvers
~~~

# Scalability

No semantic limit is imposed on valid identity public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by namespace, stable identity and eligible edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bounded candidate lookup; original label retained as noncanonical data. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownUnit`, `AmbiguousUnit`, `DefinitionConflict`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `unitId`, `definitionRevision`, `sourceRef`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Alias and edition (NotRun). Two synthetic regional “basket” units are 9 kg and 12 kg. No region yields both qualified candidates; explicit selection of the second makes 2 baskets equal 24 kg. For this module, compare closure over `canonical_identity.rs`, `collision.rs`, `definition_id.rs`, `dimension_id.rs`, `external_identifier.rs`, `identity_resolution.rs`, `namespace.rs`, `quantity_kind_id.rs`, `system_id.rs`, `unit_id.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
