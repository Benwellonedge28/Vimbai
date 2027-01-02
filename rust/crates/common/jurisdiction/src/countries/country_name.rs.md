## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `JurisdictionName`.

<!-- Country name scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns **country name** for `jurisdiction/countries`. Planned target `src/countries/country_name.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 504; no existing source is replaced. The pinned owner design declares `src/countries/country_name.rs` at line 504.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Record the declared geography, country or territorial relationship from the source perspective; containment, recognition and sovereignty are separate assertions. Keep country name separate from canonical identity, retaining profile edition, input origin and ambiguity.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Country name scoped evidence
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid country name inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Stored country display label transitions A to New A effective July 1. Same stable reference yields the known historical label at June cut and the new label at July cut.
