## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as events of their own: a beginning, an end, a new name and a successor are the days of a revision, its names and `RelationshipKind::Succeeds`.

<!-- Src Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `activation.rs`, `authority_change.rs`, `boundary_change.rs`, `dissolution.rs`, `establishment.rs`, `lifecycle_event.rs`, `merger.rs`, `renaming.rs`, `subdivision.rs`, `succession.rs`, `withdrawal.rs`. The pinned owner design declares `src/lifecycle/mod.rs` at line 900.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate effective date, source publication, and operator knowledge time. Preserve history when applying new editions or successor links. Export the declared local interfaces: `activation.rs`, `authority_change.rs`, `boundary_change.rs`, `dissolution.rs`, `establishment.rs`, `lifecycle_event.rs`, `merger.rs`, `renaming.rs`, `subdivision.rs`, `succession.rs`, `withdrawal.rs`. Imports are inert. Verify the declared composition of these previously qualified child contracts: `activation.rs`, `authority_change.rs`, `boundary_change.rs`, `dissolution.rs`, `establishment.rs`, `lifecycle_event.rs`, `merger.rs`, `renaming.rs`, `subdivision.rs`, `succession.rs`, `withdrawal.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
source publications and historical snapshots
   ↓
Src Lifecycle interface composition
   ↓
historical reporting and specialist owners
~~~

# Scalability

No semantic limit is imposed on valid lifecycle public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Effective and knowledge time (NotRun). A March 1 release effective April 1 is absent from a February 28 knowledge snapshot and is not effective for March 20 even when known. Competing claims remain distinct. For this module, compare closure over `activation.rs`, `authority_change.rs`, `boundary_change.rs`, `dissolution.rs`, `establishment.rs`, `lifecycle_event.rs`, `merger.rs`, `renaming.rs`, `subdivision.rs`, `succession.rs`, `withdrawal.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
