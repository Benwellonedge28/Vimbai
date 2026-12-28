## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`read_alpha2`: two letters in any case become capitals; anything else is refused.

| Rule | Where it is tested |
| --- | --- |
| Two letters in any case and nothing else | `two_letters_in_any_case_and_nothing_else` in `standards/iso_3166/alpha2.rs` |

<!-- Jurisdiction alpha2 contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **alpha2** for `jurisdiction/standards/iso_3166`. Planned target `src/standards/iso_3166/alpha2.rs` appears in the pinned design at source line 844; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Map codes using source authority and edition. Do not overwrite old identifiers or treat approximate cross-references as identical. Retain the original two-letter source code, namespace and edition.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Jurisdiction alpha2 contract
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid alpha2 inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Qualified identities (NotRun).** Two fixture registers assign code 012 to different territories. Unqualified lookup is Ambiguous; register A and edition S1 select A, with leading zero intact. Verify the alpha2 result tracks its own scoped evidence; an unavailable owner result stays unresolved.
