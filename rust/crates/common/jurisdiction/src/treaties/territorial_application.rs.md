## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: a treaty is first needed by Taxation (tax treaties) in P23 and by Financial Instruments in P25.

# Ownership

This file owns **territorial application** for `jurisdiction/treaties`. Planned target `src/treaties/territorial_application.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 831; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Retain source-specific perspective and qualified claim evidence. A treaty reference or claim does not assert that an obligation applies. Carry territorial application as a typed element of the treaties boundary; distinguish absent data, explicit values and failed qualification.

Territorial application reference keeps supplied knowledge and effective date independently without inferring actual treaty applicability.

# Integration

```text
source publications and historical snapshots
   ↓
territorial application
   ↓
historical reporting and specialist owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid territorial application inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): A synthetic record published March 1 effective April 1 is absent from a February snapshot and inactive March 20.

Apply [J3](../../ACCEPTANCE-148.md#j3) once implemented. Assert territorial application behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
