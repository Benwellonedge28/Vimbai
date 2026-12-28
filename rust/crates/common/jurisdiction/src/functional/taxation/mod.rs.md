## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. An area for one purpose is a place of the kind `Functional`, held with `RelationshipKind::AppliesWithin`; none is listed because no source is chosen. Taxation and customs in P23 are its first users.

<!-- Src Functional Taxation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `fiscal_scope.rs`, `tax_authority_reference.rs`, `tax_regime_reference.rs`, `tax_treaty_reference.rs`. The pinned owner design declares `src/functional/taxation/mod.rs` at line 687.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Record a scoped reference for the named function; the specialist authority independently decides treatment, reporting and policy. Export the declared local interfaces: `fiscal_scope.rs`, `special_tax_area.rs`, `tax_authority_reference.rs`, `tax_jurisdiction.rs`, `tax_regime_reference.rs`, `tax_treaty_reference.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `fiscal_scope.rs`, `tax_authority_reference.rs`, `tax_regime_reference.rs`, `tax_treaty_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
activity context and effective reference data
   ↓
Src Functional Taxation interface composition
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid functional / taxation public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Activity scope (NotRun). An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. For this module, compare closure over `fiscal_scope.rs`, `tax_authority_reference.rs`, `tax_regime_reference.rs`, `tax_treaty_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
