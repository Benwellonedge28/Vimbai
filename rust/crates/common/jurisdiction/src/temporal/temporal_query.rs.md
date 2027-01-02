## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`TemporalQuery`: the day asked about, and the day whose knowledge is used when one is given.

| Rule | Where it is tested |
| --- | --- |
| J3: a change recorded on 1 March and in effect from 1 April is neither known on 28 February nor in effect on 20 March | `a_change_is_neither_known_before_it_is_recorded_nor_in_effect_before_its_day` in `temporal/temporal_query.rs` |

<!-- Jurisdiction temporal query contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **temporal query** for `jurisdiction/temporal`. Planned target `src/temporal/temporal_query.rs` appears in the pinned design at source line 882; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Separate effective date, source publication, and operator knowledge time. Preserve history when applying new editions or successor links. Qualify temporal query with source clock or calendar and as-of cutoff, with no implicit system-date fallback.

# Integration

~~~text
source publications and historical snapshots
   ↓
Jurisdiction temporal query contract
   ↓
historical reporting and specialist owners
~~~

# Scalability

No semantic limit is imposed on valid temporal query inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Effective and knowledge time (NotRun).** A March 1 release effective April 1 is absent from a February 28 knowledge snapshot and is not effective for March 20 even when known. Competing claims remain distinct. Verify the temporal query result tracks its own scoped evidence; an unavailable owner result stays unresolved.
