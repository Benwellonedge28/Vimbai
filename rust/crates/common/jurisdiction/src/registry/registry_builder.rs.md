## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`RegistryBuilder::build` and `JurisdictionRegistry::with`. The same revision twice is kept once; with different contents it is refused. Two revisions known together may not speak of the same days. One list gives a code to one place at a time. A relationship must join two places of the register. A refused addition leaves the register in use as it was.

| Rule | Where it is tested |
| --- | --- |
| J4: an addition that disagrees is refused and leaves the register as it was | `an_addition_that_disagrees_is_refused_and_leaves_the_register_as_it_was` in `registry/registry_builder.rs` |
| The same revision twice is kept once but two different ones are refused | `the_same_revision_twice_is_kept_once_but_two_different_ones_are_refused` in `registry/registry_builder.rs` |
| Two revisions known together may not speak of the same days | `two_revisions_known_together_may_not_speak_of_the_same_days` in `registry/registry_builder.rs` |

<!-- Jurisdiction registry builder contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **registry builder** for `jurisdiction/registry`. Planned target `src/registry/registry_builder.rs` appears in the pinned design at source line 928; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Stage editioned source/overlay data without merging unresolved conflicts. Compare complete qualified references rather than display codes when activating. Carry registry builder as a typed element of the registry boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
governed sources and overlay owners
   ↓
Jurisdiction registry builder contract
   ↓
offline and migration consumers
~~~

# Scalability

No semantic limit is imposed on valid registry builder inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by qualified identities and stable overlay order. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: preserve active reference on failed staging; verify all required links before promotion. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `MigrationBlocked`, `SourceUnverified`, `VersionUnavailable`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `snapshotId`, `overlayId`, `qualifiedReference`, `sourceRef`, `validationStatus`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Overlay migration (NotRun).** Renaming keeps stable internal identity and legacy source text. A conflicting mapping or invalid relationship stops activation, preserving the previous snapshot. Verify the registry builder result tracks its own scoped evidence; an unavailable owner result stays unresolved.
