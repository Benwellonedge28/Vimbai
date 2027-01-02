## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `JurisdictionKind::Functional` and `RelationshipKind::AppliesWithin`.

<!-- Src Functional interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `customs/mod.rs`, `data_protection/mod.rs`, `financial/mod.rs`, `judicial/mod.rs`, `monetary/mod.rs`, `taxation/mod.rs`. The pinned owner design declares `src/functional/mod.rs` at line 684.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Record a scoped reference for the named function; the specialist authority independently decides treatment, reporting and policy. Export the declared local interfaces: `customs/`, `data_protection/`, `environmental/`, `financial/`, `judicial/`, `labour/`, `monetary/`, `taxation/`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `customs/mod.rs`, `data_protection/mod.rs`, `financial/mod.rs`, `judicial/mod.rs`, `monetary/mod.rs`, `taxation/mod.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
activity context and effective reference data
   ↓
Src Functional interface composition
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid functional public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Activity scope (NotRun). An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. For this module, compare closure over `customs/mod.rs`, `data_protection/mod.rs`, `financial/mod.rs`, `judicial/mod.rs`, `monetary/mod.rs`, `taxation/mod.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
