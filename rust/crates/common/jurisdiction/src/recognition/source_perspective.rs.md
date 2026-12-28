## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is the source of each `RecognitionClaim`.

# Ownership

This file owns **source perspective** for `jurisdiction/recognition`. Planned target `src/recognition/source_perspective.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 822; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Retain source-specific perspective and qualified claim evidence. A treaty reference or claim does not assert that an obligation applies. Record the issuer and edition as part of the claim; agreement in text does not establish source equivalence.

A supplied perspective reference does not establish universal recognition and retains its own provenance.

# Integration

```text
source publications and historical snapshots
   ↓
source perspective
   ↓
historical reporting and specialist owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid source perspective inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Sources P and Q disagree after publication; a P-qualified view returns P and a combined list retains both.

Apply [J3](../../ACCEPTANCE-148.md#j3) once implemented. Assert source perspective behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
