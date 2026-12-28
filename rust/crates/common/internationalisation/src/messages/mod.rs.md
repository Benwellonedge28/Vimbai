## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Messages with typed values.

<!-- Src Messages interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `arguments.rs`, `descriptor.rs`, `identifier.rs`, `pattern.rs`, `registry.rs`, `resolution.rs`. The pinned owner design declares `src/messages/mod.rs` at line 1436.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Render only validated typed arguments and approved catalogue entries with provenance; no expression execution, hidden writes or changes to identifiers. Export the declared local interfaces: `arguments.rs`, `compatibility/`, `descriptor.rs`, `formatting/`, `identifier.rs`, `pattern.rs`, `registry.rs`, `resolution.rs`, `validation/`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `arguments.rs`, `descriptor.rs`, `identifier.rs`, `pattern.rs`, `registry.rs`, `resolution.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
supplied values and validated language resources
   ↓
Src Messages interface composition
   ↓
localized document or user interface
~~~

# Scalability

No semantic limit is imposed on valid messages public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by pinned catalogue, declared fallback and typed arguments. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: treat supplied text as inert and use context-specific escaping. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ResourceMissing`, `ArgumentMismatch`, `RevisionRequired`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `resourceId`, `catalogueEdition`, `argumentSchema`, `localeRef`, `reviewStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Messages and names (NotRun). An incompatible placeholder schema blocks rendering instead of changing exact arguments. A mononym and partial address render only supplied fields. For this module, compare closure over `arguments.rs`, `descriptor.rs`, `identifier.rs`, `pattern.rs`, `registry.rs`, `resolution.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
