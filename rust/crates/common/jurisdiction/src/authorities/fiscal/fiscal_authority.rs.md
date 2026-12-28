## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `AuthorityKind::Revenue` and `Customs`.

# Ownership

This file owns **fiscal authority** for `jurisdiction/authorities/fiscal`. Planned target `src/authorities/fiscal/fiscal_authority.rs` appears in the [pinned design](../../../JURISDICTION-DESIGN.md) at source line 583; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Qualify the referenced authority by mandate, effective scope, function and perspective. A directory record cannot grant authority or decide applicability. Carry fiscal authority as a typed element of the authorities / fiscal boundary; distinguish absent data, explicit values and failed qualification.

Fiscal record references preserve supplied mandate scope and edition independently of payment or collection status.

# Integration

```text
activity context and effective reference data
   ↓
fiscal authority
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid fiscal authority inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Source F at E1 and E2 gives differing coverage; a pinned E1 fiscal query returns E1 and no payment decision.

Apply [J2](../../../ACCEPTANCE-148.md#j2) once implemented. Assert fiscal authority behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
