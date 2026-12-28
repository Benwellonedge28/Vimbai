## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`JurisdictionDefinition` and `CodeAssignment`. Two names in one language, or two codes of one list, on one day are refused. A renamed place keeps its identity and its old name for old days. No tax rate, balance, entry or personal record is held.

| Rule | Where it is tested |
| --- | --- |
| A renamed place keeps its identity and its old name for old days | `a_renamed_place_keeps_its_identity_and_its_old_name_for_old_days` in `definition/jurisdiction_definition.rs` |
| Two names or two codes of one list on one day are refused | `two_names_or_two_codes_of_one_list_on_one_day_are_refused` in `definition/jurisdiction_definition.rs` |
| A business cannot make a country | `a_business_cannot_make_a_country_and_a_country_is_not_a_business_note` in `definition/jurisdiction_definition.rs` |

<!-- Jurisdiction jurisdiction definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **jurisdiction definition** for `jurisdiction/definition`. Planned target `src/definition/jurisdiction_definition.rs` appears in the pinned design at source line 465; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Define stable identities and editioned relationships; retain original labels, source perspective and effective validity, even when multiple definitions coexist. Carry jurisdiction definition as a typed element of the definition boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Jurisdiction jurisdiction definition contract
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid jurisdiction definition inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Qualified identities (NotRun).** Two fixture registers assign code 012 to different territories. Unqualified lookup is Ambiguous; register A and edition S1 select A, with leading zero intact. Verify the jurisdiction definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.
