## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. An area for one purpose is a place of the kind `Functional`, held with `RelationshipKind::AppliesWithin`; none is listed because no source is chosen. Taxation and customs in P23 are its first users.

# Ownership

This file owns **functional / environmental public surface** for `jurisdiction/functional/environmental`. Planned target `src/functional/environmental/mod.rs` appears in the [pinned design](../../../JURISDICTION-DESIGN.md) at source line 730; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Record a scoped reference for the named function; the specialist authority independently decides treatment, reporting and policy. Export the declared local interfaces: `environmental_jurisdiction.rs`, `resource_authority_scope.rs`. Imports are inert.

The environmental facade exposes jurisdiction and resource-authority scope separately, never replacing missing resource scope with an area classification.

# Integration

```text
activity context and effective reference data
   ↓
functional / environmental public surface
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid functional / environmental public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture area A has an environmental candidate but lacks resource scope; facade returns candidate A and unresolved resource context.

Apply [J2](../../../ACCEPTANCE-148.md#j2) once implemented. Assert functional / environmental public surface behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
