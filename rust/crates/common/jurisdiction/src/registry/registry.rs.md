## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`JurisdictionRegistry` and `bundled`, the register that comes with the program. `in_effect` gives the revision for a day as known then; a place the register never heard of is an error.

| Rule | Where it is tested |
| --- | --- |
| The bundled register knows Zimbabwe and what came before it | `the_register_that_comes_with_the_program_knows_zimbabwe_and_what_came_before_it` in `registry/registry.rs` |

<!-- Jurisdiction registry contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **registry** for `jurisdiction/registry`. Planned target `src/registry/registry.rs` appears in the pinned design at source line 926; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Stage editioned source/overlay data without merging unresolved conflicts. Compare complete qualified references rather than display codes when activating. Carry registry as a typed element of the registry boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
governed sources and overlay owners
   ↓
Jurisdiction registry contract
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid registry inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Overlay migration (NotRun).** Renaming keeps stable internal identity and legacy source text. A conflicting mapping or invalid relationship stops activation, preserving the previous snapshot. Verify the registry result tracks its own scoped evidence; an unavailable owner result stays unresolved.
