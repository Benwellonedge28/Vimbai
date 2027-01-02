## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

When something is in effect, and when Vimbai knew it, kept apart.

<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `date_integration.rs`, `effective_period.rs`, `temporal_query.rs`, `temporal_relationship.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 878.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Separate effective date, source publication, and operator knowledge time. Preserve history when applying new editions or successor links. Export the declared local interfaces: `date_integration.rs`, `effective_period.rs`, `knowledge_time.rs`, `publication_time.rs`, `temporal_query.rs`, `temporal_relationship.rs`. Imports are inert. Keep the previously verified interfaces `date_integration.rs`, `effective_period.rs`, `temporal_query.rs`, `temporal_relationship.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
source publications and historical snapshots
   ↓
Src Temporal composition boundary
   ↓
historical reporting and specialist owners
~~~

# Scalability

No semantic limit is imposed on valid temporal public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Effective and knowledge time (NotRun). A March 1 release effective April 1 is absent from a February 28 knowledge snapshot and is not effective for March 20 even when known. Competing claims remain distinct. Exercise the composition with the verified neighboring interfaces `date_integration.rs`, `effective_period.rs`, `temporal_query.rs`, `temporal_relationship.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
