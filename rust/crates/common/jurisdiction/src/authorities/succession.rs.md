## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`AuthoritySuccession`: a later authority took over from an earlier one from a day. A renamed body is the same authority. Nobody takes over from itself through others.

| Rule | Where it is tested |
| --- | --- |
| None takes over from itself | `authorities_work_for_places_of_the_register_on_their_days_and_none_takes_over_from_itself` in `registry/registry_builder.rs` |

# Ownership

This file owns **succession** for `jurisdiction/authorities`. Planned target `src/authorities/succession.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 557; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Qualify the referenced authority by mandate, effective scope, function and perspective. A directory record cannot grant authority or decide applicability. Carry succession as a typed element of the authorities boundary; distinguish absent data, explicit values and failed qualification.

Successor identity does not overwrite predecessor references or history.

# Integration

```text
activity context and effective reference data
   ↓
succession
   ↓
specialist authority owners
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid succession inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by purpose, effective instant and authority edition. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: retain only relevant authorized context; no mutation of policy or operational records. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MissingContext`, `OutOfScope`, `MultipleApplicable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `activityRef`, `scopeKind`, `authorityRef`, `sourcePerspective`, `effectiveTime`, `qualification`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Registry edition E2 lists successor S to P; a query pinned to E1 still resolves historical P.

Apply [J2](../../ACCEPTANCE-148.md#j2) once implemented. Assert succession behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
