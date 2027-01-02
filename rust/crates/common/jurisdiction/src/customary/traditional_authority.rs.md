## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `AuthorityDefinition`; no traditional authority is listed.

# Ownership

This file owns **traditional authority** for `jurisdiction/customary`. Planned target `src/customary/traditional_authority.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 652; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Keep the named reference and activity-specific scope distinct from administrative ownership; membership or classification is not a legal determination. Carry traditional authority as a typed element of the customary boundary; distinguish absent data, explicit values and failed qualification.

Traditional authority reference retains the original community-supplied scope without inferring governmental delegation.

# Integration

```text
activity context and effective reference data
   ↓
traditional authority
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid traditional authority inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture identity T is listed in traditional register R; a governmental query does not use T unless an explicit separate binding exists.

Apply [J2](../../ACCEPTANCE-148.md#j2) once implemented. Assert traditional authority behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
