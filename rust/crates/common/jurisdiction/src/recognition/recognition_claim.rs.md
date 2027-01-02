## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`RecognitionClaim` and `claims_about`. Claims are returned in a fixed order that does not depend on the order they were written down, and are not weighed against each other. A business's own place takes no position.

| Rule | Where it is tested |
| --- | --- |
| Two claimants that disagree both stay, in the same order whatever order they came in | `two_claimants_that_disagree_both_stay_in_the_same_order_whatever_order_they_came_in` in `recognition/recognition_claim.rs` |

# Ownership

This file owns **recognition claim** for `jurisdiction/recognition`. Planned target `src/recognition/recognition_claim.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 817; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Retain source-specific perspective and qualified claim evidence. A treaty reference or claim does not assert that an obligation applies. Carry recognition claim as a typed element of the recognition boundary; distinguish absent data, explicit values and failed qualification.

Claim effective interval is separate from date when publication was known.

# Integration

```text
source publications and historical snapshots
   ↓
recognition claim
   ↓
historical reporting and specialist owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid recognition claim inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): A claim published March 1 effective April 1 is not present in a February knowledge snapshot and is inactive March 20.

Apply [J3](../../ACCEPTANCE-148.md#j3) once implemented. Assert recognition claim behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
