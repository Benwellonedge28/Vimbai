## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is the days and `KnownPeriod` of each `RecognitionClaim`.

<!-- Jurisdiction claim history contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **claim history** for `jurisdiction/recognition`. Planned target `src/recognition/claim_history.rs` appears in the pinned design at source line 823; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Retain source-specific perspective and qualified claim evidence. A treaty reference or claim does not assert that an obligation applies. Carry claim history as a typed element of the recognition boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
source publications and historical snapshots
   ↓
Jurisdiction claim history contract
   ↓
historical reporting and specialist owners
~~~

# Scalability

No semantic limit is imposed on valid claim history inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Effective and knowledge time (NotRun).** A March 1 release effective April 1 is absent from a February 28 knowledge snapshot and is not effective for March 20 even when known. Competing claims remain distinct. Verify the claim history result tracks its own scoped evidence; an unavailable owner result stays unresolved.
