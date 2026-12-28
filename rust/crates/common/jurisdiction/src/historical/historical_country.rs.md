## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The changes the owner's users meet: Southern Rhodesia until 18 April 1980 and Zimbabwe from then, Swaziland renamed Eswatini on 19 April 2018, the Netherlands Antilles until 10 October 2010 and the three places that followed it, and South Sudan from 9 July 2011. Rhodesia and Zimbabwe Rhodesia, as claims, are not recorded. This is the one definition; `countries/historical_country.rs` uses it.

| Rule | Where it is tested |
| --- | --- |
| The bundled register knows Zimbabwe and what came before it | `the_register_that_comes_with_the_program_knows_zimbabwe_and_what_came_before_it` in `registry/registry.rs` |

<!-- Jurisdiction historical country contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **historical country** for `jurisdiction/historical`. Planned target `src/historical/historical_country.rs` appears in the pinned design at source line 889; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Separate effective date, source publication, and operator knowledge time. Preserve history when applying new editions or successor links. Compare original and resolved historical country representations. Halt on semantic loss and retain original historic evidence.

# Integration

~~~text
source publications and historical snapshots
   ↓
Jurisdiction historical country contract
   ↓
historical reporting and specialist owners
~~~

# Scalability

No semantic limit is imposed on valid historical country inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Effective and knowledge time (NotRun).** A March 1 release effective April 1 is absent from a February 28 knowledge snapshot and is not effective for March 20 even when known. Competing claims remain distinct. Verify the historical country result tracks its own scoped evidence; an unavailable owner result stays unresolved.
