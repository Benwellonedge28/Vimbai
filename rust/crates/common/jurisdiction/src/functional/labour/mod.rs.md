## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. An area for one purpose is a place of the kind `Functional`, held with `RelationshipKind::AppliesWithin`; none is listed because no source is chosen. Taxation and customs in P23 are its first users.

# Ownership

This file owns **functional / labour public surface** for `jurisdiction/functional/labour`. Planned target `src/functional/labour/mod.rs` appears in the [pinned design](../../../JURISDICTION-DESIGN.md) at source line 725; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Record a scoped reference for the named function; the specialist authority independently decides treatment, reporting and policy. Export the declared local interfaces: `employment_scope.rs`, `labour_jurisdiction.rs`. Imports are inert.

The labour facade keeps employment scope independent of territorial reference metadata.

# Integration

```text
activity context and effective reference data
   ↓
functional / labour public surface
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid functional / labour public surface inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture identifies labour area A but leaves employment scope unknown; result remains incomplete and no employment determination is emitted.

Apply [J2](../../../ACCEPTANCE-148.md#j2) once implemented. Assert functional / labour public surface behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
