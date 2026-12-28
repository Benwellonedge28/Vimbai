## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `AuthorityKind`.

# Ownership

This file owns **authorities / fiscal public surface** for `jurisdiction/authorities/fiscal`. Planned target `src/authorities/fiscal/mod.rs` appears in the [pinned design](../../../JURISDICTION-DESIGN.md) at source line 580; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Qualify the referenced authority by mandate, effective scope, function and perspective. A directory record cannot grant authority or decide applicability. Export the declared local interfaces: `customs_authority.rs`, `fiscal_authority.rs`, `revenue_authority.rs`. Imports are inert.

The fiscal facade returns customs, fiscal and revenue directory records separately and does not combine absent mandates into a general fiscal authority.

# Integration

```text
activity context and effective reference data
   ↓
authorities / fiscal public surface
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid authorities / fiscal public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture has customs candidate C, fiscal candidate F, missing revenue candidate; facade preserves each result and returns unresolved revenue.

Apply [J2](../../../ACCEPTANCE-148.md#j2) once implemented. Assert authorities / fiscal public surface behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
