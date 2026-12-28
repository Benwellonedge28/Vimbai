## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What places were called before and what came before them.

<!-- Src Historical module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named historical module interfaces, including `historical_authority.rs`, `historical_boundary.rs`, `historical_code.rs`, `historical_country.rs`, `historical_jurisdiction.rs`, `historical_lookup.rs`, `historical_territory.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`. The pinned owner design declares `src/historical/mod.rs` at line 887.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate effective date, source publication, and operator knowledge time. Preserve history when applying new editions or successor links. Export the declared local interfaces: `historical_authority.rs`, `historical_boundary.rs`, `historical_code.rs`, `historical_country.rs`, `historical_jurisdiction.rs`, `historical_lookup.rs`, `historical_territory.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`. Imports are inert. Expose each previously verified child interface only in its declared role: `historical_authority.rs`, `historical_boundary.rs`, `historical_code.rs`, `historical_country.rs`, `historical_jurisdiction.rs`, `historical_lookup.rs`, `historical_territory.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`. Importing the group dispatches no work.

# Integration

~~~text
source publications and historical snapshots
   ↓
Src Historical module boundary
   ↓
historical reporting and specialist owners
~~~

# Scalability

No semantic limit is imposed on valid historical public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Effective and knowledge time (NotRun). A March 1 release effective April 1 is absent from a February 28 knowledge snapshot and is not effective for March 20 even when known. Competing claims remain distinct. In a synthetic composition fixture, import each previously qualified child (`historical_authority.rs`, `historical_boundary.rs`, `historical_code.rs`, `historical_country.rs`, `historical_jurisdiction.rs`, `historical_lookup.rs`, `historical_territory.rs`, `predecessor.rs`, `successor.rs`, `timeline.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
