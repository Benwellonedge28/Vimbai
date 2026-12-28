## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `register_own_places` in `custom/registration.rs`.

<!-- Administrative overlay scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns **administrative overlay** for `jurisdiction/custom`. Planned target `src/custom/administrative_overlay.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 983; no existing source is replaced. The pinned owner design declares `src/custom/administrative_overlay.rs` at line 983.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Stage editioned source/overlay data without merging unresolved conflicts. Compare complete qualified references rather than display codes when activating. Carry administrative overlay as a typed element of the custom boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
governed sources and overlay owners
   ↓
Administrative overlay scoped evidence
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid administrative overlay inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Local overlay adds region X in fixture namespace T. It can coexist with an external catalogue's region X but must not replace or merge that scoped reference without approved mapping.
