## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Which place is meant, and which places apply on a day. None is chosen when two could be meant.

<!-- Src Resolution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `ambiguity.rs`, `candidate.rs`, `code_resolution.rs`, `conflicting_claim.rs`, `historical_resolution.rs`, `identity_resolution.rs`, `name_resolution.rs`, `resolution_evidence.rs`, `resolution_request.rs`, `resolution_result.rs`, `resolver.rs`, `scope_resolution.rs`, `territorial_resolution.rs`. The pinned owner design declares `src/resolution/mod.rs` at line 800.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Evaluate only explicitly supplied dimension, date and source context. Preserve the separate positions when multiple eligible candidates remain. Export the declared local interfaces: `ambiguity.rs`, `candidate.rs`, `code_resolution.rs`, `conflicting_claim.rs`, `historical_resolution.rs`, `identity_resolution.rs`, `name_resolution.rs`, `resolution_evidence.rs`, `resolution_request.rs`, `resolution_result.rs`, `resolver.rs`, `scope_resolution.rs`, `territorial_resolution.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `ambiguity.rs`, `candidate.rs`, `code_resolution.rs`, `conflicting_claim.rs`, `historical_resolution.rs`, `identity_resolution.rs`, `name_resolution.rs`, `resolution_evidence.rs`, `resolution_request.rs`, `resolution_result.rs`, `resolver.rs`, `scope_resolution.rs`, `territorial_resolution.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
activity context and effective reference data
   ↓
Src Resolution interface composition
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid resolution public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Activity scope (NotRun). An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. For this module, compare closure over `ambiguity.rs`, `candidate.rs`, `code_resolution.rs`, `conflicting_claim.rs`, `historical_resolution.rs`, `identity_resolution.rs`, `name_resolution.rs`, `resolution_evidence.rs`, `resolution_request.rs`, `resolution_result.rs`, `resolver.rs`, `scope_resolution.rs`, `territorial_resolution.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
