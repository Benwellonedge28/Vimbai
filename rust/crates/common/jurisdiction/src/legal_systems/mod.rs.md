## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: nothing in Vimbai asks which legal system applies yet, and the design leaves the legal reasoning to the parts that own a rule. Accounting standards (P16 step 7) and contracts (step 8) may be its first users.

<!-- Src Legal Systems interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `civil_law_reference.rs`, `common_law_reference.rs`, `customary_law_reference.rs`, `judicial_reference.rs`, `legal_basis.rs`, `legal_family.rs`, `legal_source.rs`, `legal_system.rs`, `legal_system_definition.rs`, `legal_system_relationship.rs`, `mixed_system_reference.rs`, `religious_law_reference.rs`, `statutory_reference.rs`. The pinned owner design declares `src/legal_systems/mod.rs` at line 597.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep the named reference and activity-specific scope distinct from administrative ownership; membership or classification is not a legal determination. Export the declared local interfaces: `civil_law_reference.rs`, `common_law_reference.rs`, `customary_law_reference.rs`, `judicial_reference.rs`, `legal_basis.rs`, `legal_family.rs`, `legal_source.rs`, `legal_system.rs`, `legal_system_definition.rs`, `legal_system_relationship.rs`, `mixed_system_reference.rs`, `religious_law_reference.rs`, `statutory_reference.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `civil_law_reference.rs`, `common_law_reference.rs`, `customary_law_reference.rs`, `judicial_reference.rs`, `legal_basis.rs`, `legal_family.rs`, `legal_source.rs`, `legal_system.rs`, `legal_system_definition.rs`, `legal_system_relationship.rs`, `mixed_system_reference.rs`, `religious_law_reference.rs`, `statutory_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
activity context and effective reference data
   ↓
Src Legal Systems interface composition
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid legal systems public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Activity scope (NotRun). An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. For this module, compare closure over `civil_law_reference.rs`, `common_law_reference.rs`, `customary_law_reference.rs`, `judicial_reference.rs`, `legal_basis.rs`, `legal_family.rs`, `legal_source.rs`, `legal_system.rs`, `legal_system_definition.rs`, `legal_system_relationship.rs`, `mixed_system_reference.rs`, `religious_law_reference.rs`, `statutory_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
