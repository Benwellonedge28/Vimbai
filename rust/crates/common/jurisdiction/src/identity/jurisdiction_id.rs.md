## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`JurisdictionId`, written `namespace/key` such as `vimbai/zw`. The key is chosen once and does not follow a later name or code.

| Rule | Where it is tested |
| --- | --- |
| An identity reads back as it was written, and anything else is refused | `an_identity_reads_back_as_it_was_written` in `identity/jurisdiction_id.rs` |

<!-- Jurisdiction jurisdiction id contract; planned design only, no implementation claimed. -->

# Ownership

This file owns **jurisdiction id** for `jurisdiction/identity`. Planned target `src/identity/jurisdiction_id.rs` appears in the pinned design at source line 449; no existing source is replaced.

# Does not own

This file does not own legal or regulatory decisions, tax rules, licensing, Tenancy, security policy, financial recognition or posting; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Define stable identities and editioned relationships; retain original labels, source perspective and effective validity, even when multiple definitions coexist. Validate jurisdiction id in its namespace and edition; compare qualified references rather than bare labels.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Jurisdiction jurisdiction id contract
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid jurisdiction id inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** **Qualified identities (NotRun).** Two fixture registers assign code 012 to different territories. Unqualified lookup is Ambiguous; register A and edition S1 select A, with leading zero intact. Verify the jurisdiction id result tracks its own scoped evidence; an unavailable owner result stays unresolved.
