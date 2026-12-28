## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `AuthorityKind::Customs`.

# Ownership

This file owns **customs authority** for `jurisdiction/authorities/fiscal`. Planned target `src/authorities/fiscal/customs_authority.rs` appears in the [pinned design](../../../JURISDICTION-DESIGN.md) at source line 582; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Qualify the referenced authority by mandate, effective scope, function and perspective. A directory record cannot grant authority or decide applicability. Carry customs authority as a typed element of the authorities / fiscal boundary; distinguish absent data, explicit values and failed qualification.

Customs authority classification is separate from fiscal reporting authority and requires an explicit activity and territory reference.

# Integration

```text
activity context and effective reference data
   ↓
customs authority
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid customs authority inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture C lists authority A for customs only; a revenue reporting request cannot resolve A solely from C.

Apply [J2](../../../ACCEPTANCE-148.md#j2) once implemented. Assert customs authority behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
