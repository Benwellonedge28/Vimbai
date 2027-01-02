## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`register_own_places`: a business adds places in `organisation`, `private` or `custom`, which may contain, overlap or be associated with public places and never change them. Built, waiting for its user: no Book screen adds such a place yet.

| Rule | Where it is tested |
| --- | --- |
| A sales region holds countries and changes none of them | `a_sales_region_holds_countries_and_changes_none_of_them` in `custom/registration.rs` |

# Ownership

This file owns **registration** for `jurisdiction/custom`. Planned target `src/custom/registration.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 985; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting.

# Invariants

Stage editioned source/overlay data without merging unresolved conflicts. Compare complete qualified references rather than display codes when activating. Validate the entire registration candidate before promotion. An incomplete candidate cannot publish a canonical entry.

Custom register identifiers remain stable through a label change and activate only upon valid relationship mapping.

# Integration

```text
governed sources and overlay owners
   ↓
registration
   ↓
offline and migration consumers
```

Accept qualified input and return a versioned result or typed issue. Link source evidence without turning a successful lookup into a business decision.

# Scalability

No semantic limit is imposed on valid registration inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

File-specific proposed acceptance (NotRun): Synthetic register R1 changes label from One to Two but a conflicting territory mapping blocks activation and preserves E1.

Apply [J4](../../ACCEPTANCE-148.md#j4) once implemented. Assert registration behaviour against its fixture including the applicable typed failure. Current result: **NotRun**.
