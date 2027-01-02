## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: a regulatory regime is first needed by Compliance and Taxation in P23.

# Ownership

This file owns **regime** for `jurisdiction/regimes`. Planned target `src/regimes/regime.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 742; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Evaluate only explicitly supplied dimension, date and source context. Preserve the separate positions when multiple eligible candidates remain. Carry regime as a typed element of the regimes boundary; distinguish absent data, explicit values and failed qualification.

Regime record maps a supplied activity context and scope, never rule outcomes.

# Integration

```text
activity context and effective reference data
   ↓
regime
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid regime inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Fixture lists regime R for activity X in A; requesting Y returns no qualified R and no compliance result.

Apply [J2](../../ACCEPTANCE-148.md#j2) once implemented. Assert regime behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
