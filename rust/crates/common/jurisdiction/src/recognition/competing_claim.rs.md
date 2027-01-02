## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `claims_about`, which keeps every claim and settles none.

# Ownership

This file owns **competing claim** for `jurisdiction/recognition`. Planned target `src/recognition/competing_claim.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 821; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Retain source-specific perspective and qualified claim evidence. A treaty reference or claim does not assert that an obligation applies. Carry competing claim as a typed element of the recognition boundary; distinguish absent data, explicit values and failed qualification.

Competing claims are independently versioned and never resolved by insertion order.

# Integration

```text
source publications and historical snapshots
   ↓
competing claim
   ↓
historical reporting and specialist owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid competing claim inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Synthetic claims A and B known at the same date remain two records even when input order is reversed.

Apply [J3](../../ACCEPTANCE-148.md#j3) once implemented. Assert competing claim behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
