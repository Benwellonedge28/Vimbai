## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `AuthorityDefinition`; no aviation authority is listed.

# Ownership

This file owns **aviation authority** for `jurisdiction/aviation`. Planned target `src/aviation/aviation_authority.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 672; no existing source is replaced.

Exact repository placement verified against [pinned master](../../JURISDICTION-DESIGN.md) line 672 for `rust/crates/common/jurisdiction/src/aviation/aviation_authority.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Require the applicable activity, source and scope for nonordinary geographic reference; a coordinate, registration or location alone is insufficient evidence. Carry aviation authority as a typed element of the aviation boundary; distinguish absent data, explicit values and failed qualification.

Reconciliation rule: Aviation-authority reference is an opaque jurisdiction catalogue identity, with authority edition and declared activity context; it does not decide airworthiness, permissions, routes or aircraft operation.

# Integration

```text
activity context and effective reference data
   ↓
aviation authority
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid aviation authority inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Two fictitious administrative registries share a label and carry distinct reference editions. Return ambiguity when activity context absent; no inferred licensing, registration or operational result.

Case trace: [j2](../../ACCEPTANCE-148.md#j2).

Apply [J2](../../ACCEPTANCE-148.md#j2) once implemented. Assert aviation authority behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
