## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as events of their own: a beginning, an end, a new name and a successor are the days of a revision, its names and `RelationshipKind::Succeeds`.

<!-- Jurisdiction authority change contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **authority change** for `jurisdiction/lifecycle`. Planned target `src/lifecycle/authority_change.rs` appears in the pinned design at source line 905; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Separate effective date, source publication, and operator knowledge time. Preserve history when applying new editions or successor links. Carry authority change as a typed element of the lifecycle boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
source publications and historical snapshots
   ↓
Jurisdiction authority change contract
   ↓
historical reporting and specialist owners
~~~

# Scalability

No semantic limit is imposed on valid authority change inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Effective and knowledge time (NotRun).** A March 1 release effective April 1 is absent from a February 28 knowledge snapshot and is not effective for March 20 even when known. Competing claims remain distinct. Verify the authority change result tracks its own scoped evidence; an unavailable owner result stays unresolved.
