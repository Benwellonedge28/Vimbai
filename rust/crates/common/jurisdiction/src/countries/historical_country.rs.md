## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `historical/historical_country.rs`, the file that defines it.

<!-- Historical country scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns **historical country** for `jurisdiction/countries`. Planned target `src/countries/historical_country.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 508; no existing source is replaced. The pinned owner design declares `src/countries/historical_country.rs` at line 508.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Record the declared geography, country or territorial relationship from the source perspective; containment, recognition and sovereignty are separate assertions. Compare original and resolved historical country representations. Halt on semantic loss and retain original historic evidence.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Historical country scoped evidence
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid historical country inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Preserve predecessor P valid before date D and successor Q valid from D. Looking up P at an earlier cut must not produce Q or infer automatic succession outside the reference map.
