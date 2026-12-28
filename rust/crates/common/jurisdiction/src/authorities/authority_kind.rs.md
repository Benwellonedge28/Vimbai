## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`AuthorityKind`: the sixteen kinds of work of section 22. One authority may do several.

# Ownership

This file owns **authority kind** for `jurisdiction/authorities`. Planned target `src/authorities/authority_kind.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 552; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Qualify the referenced authority by mandate, effective scope, function and perspective. A directory record cannot grant authority or decide applicability. Carry authority kind as a typed element of the authorities boundary; distinguish absent data, explicit values and failed qualification.

An authority kind is a supplied classification, not evidence of mandate or permission.

# Integration

```text
activity context and effective reference data
   ↓
authority kind
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid authority kind inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): A row labelled municipal has no mandate record; municipal classification remains visible but qualified authority remains unresolved.

Apply [J2](../../ACCEPTANCE-148.md#j2) once implemented. Assert authority kind behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
