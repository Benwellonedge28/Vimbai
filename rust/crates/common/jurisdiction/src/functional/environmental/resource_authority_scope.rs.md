## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. An area for one purpose is a place of the kind `Functional`, held with `RelationshipKind::AppliesWithin`; none is listed because no source is chosen. Taxation and customs in P23 are its first users.

<!-- Jurisdiction resource authority scope contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **resource authority scope** for `jurisdiction/functional/environmental`. Planned target `src/functional/environmental/resource_authority_scope.rs` appears in the pinned design at source line 732; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Record a scoped reference for the named function; the specialist authority independently decides treatment, reporting and policy. Carry resource authority scope as a typed element of the functional / environmental boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
activity context and effective reference data
   ↓
Jurisdiction resource authority scope contract
   ↓
specialist authority owners
~~~

# Scalability

No semantic limit is imposed on valid resource authority scope inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Activity scope (NotRun).** An operator works in A, resides in B and sells into C. Export and residency requests return their own candidates. An omitted activity context fails explicitly instead of choosing the first territory. Verify the resource authority scope result tracks its own scoped evidence; an unavailable owner result stays unresolved.
