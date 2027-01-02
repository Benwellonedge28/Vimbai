## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Nothing in Vimbai needs embassies, international installations or space registrations yet, and no source for them is chosen.

<!-- Src Extraterritorial interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `diplomatic_reference.rs`, `extraterritorial_scope.rs`, `immunity_reference.rs`, `space_registration_reference.rs`, `treaty_scope.rs`. The pinned owner design declares `src/extraterritorial/mod.rs` at line 675.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Require the applicable activity, source and scope for nonordinary geographic reference; a coordinate, registration or location alone is insufficient evidence. Export the declared local interfaces: `diplomatic_reference.rs`, `extraterritorial_scope.rs`, `immunity_reference.rs`, `international_installation.rs`, `space_registration_reference.rs`, `treaty_scope.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `diplomatic_reference.rs`, `extraterritorial_scope.rs`, `immunity_reference.rs`, `space_registration_reference.rs`, `treaty_scope.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
activity context and effective reference data
   ↓
Src Extraterritorial interface composition
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid extraterritorial public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Activity scope (NotRun). An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. For this module, compare closure over `diplomatic_reference.rs`, `extraterritorial_scope.rs`, `immunity_reference.rs`, `space_registration_reference.rs`, `treaty_scope.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
