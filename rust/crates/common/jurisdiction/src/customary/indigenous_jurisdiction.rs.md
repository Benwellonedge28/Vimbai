## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. No customary or indigenous place is listed: no source is chosen, and such places are recorded only from a source the communities themselves recognise.

# Ownership

This file owns **indigenous jurisdiction** for `jurisdiction/customary`. Planned target `src/customary/indigenous_jurisdiction.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 653; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Keep the named reference and activity-specific scope distinct from administrative ownership; membership or classification is not a legal determination. Carry indigenous jurisdiction as a typed element of the customary boundary; distinguish absent data, explicit values and failed qualification.

Indigenous directory entries retain source perspective independently of other supplied classifications.

# Integration

```text
activity context and effective reference data
   ↓
indigenous jurisdiction
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid indigenous jurisdiction inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Synthetic C1 and C2 records describe one named region under different perspectives; both remain separately attributed.

Apply [J2](../../ACCEPTANCE-148.md#j2) once implemented. Assert indigenous jurisdiction behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
