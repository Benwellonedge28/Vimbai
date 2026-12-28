## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Nothing in Vimbai needs embassies, international installations or space registrations yet, and no source for them is chosen.

# Ownership

This file owns **international installation** for `jurisdiction/extraterritorial`. Planned target `src/extraterritorial/international_installation.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 679; no existing source is replaced.

Exact planned placement: [pinned master](../../JURISDICTION-DESIGN.md) at source line 679; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Require the applicable activity, source and scope for nonordinary geographic reference; a coordinate, registration or location alone is insufficient evidence. Carry international installation as a typed element of the extraterritorial boundary; distinguish absent data, explicit values and failed qualification.

Reconciliation rule: Jurisdiction catalogue entry preserves source descriptor and dataset edition rather than asserting legal applicability to an activity.

# Integration

```text
activity context and effective reference data
   ↓
international installation
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid international installation inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic installation catalogue records use same title under distinct jurisdiction refs; read view retains both and applicability unknown.

Apply [J2](../../ACCEPTANCE-148.md#j2) once implemented. Assert international installation behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
