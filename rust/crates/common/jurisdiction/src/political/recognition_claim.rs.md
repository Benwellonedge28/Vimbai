## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `recognition/recognition_claim.rs`.

# Ownership

This file owns **recognition claim** for `jurisdiction/political`. Planned target `src/political/recognition_claim.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 540; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Record the declared geography, country or territorial relationship from the source perspective; containment, recognition and sovereignty are separate assertions. Carry recognition claim as a typed element of the political boundary; distinguish absent data, explicit values and failed qualification.

Recognition claim representation retains original claimant and source register without asserting prevailing status.

# Integration

```text
qualified territorial registers or legacy records
   ↓
recognition claim
   ↓
reference resolvers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid recognition claim inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic sources attach conflicting claims to code 012; qualified source A returns only A's claim.

Apply [J1](../../ACCEPTANCE-148.md#j1) once implemented. Assert recognition claim behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
