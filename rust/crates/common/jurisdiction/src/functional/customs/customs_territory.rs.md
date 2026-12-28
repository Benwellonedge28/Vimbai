## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `JurisdictionKind::Functional`.

# Ownership

This file owns **customs territory** for `jurisdiction/functional/customs`. Planned target `src/functional/customs/customs_territory.rs` appears in the [pinned design](../../../JURISDICTION-DESIGN.md) at source line 697; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Record a scoped reference for the named function; the specialist authority independently decides treatment, reporting and policy. Carry customs territory as a typed element of the functional / customs boundary; distinguish absent data, explicit values and failed qualification.

Customs territory reference is qualified by the requested activity, not automatically the resident territory.

# Integration

```text
activity context and effective reference data
   ↓
customs territory
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid customs territory inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture residence A and customs activity B return B's supplied customs candidate only.

Apply [J2](../../../ACCEPTANCE-148.md#j2) once implemented. Assert customs territory behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
