## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: the sort of a place is `JurisdictionKind`, and no other classification of places is needed yet.

<!-- Membership scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns **membership** for `jurisdiction/classification`. Planned target `src/classification/membership.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 481; no existing source is replaced. The pinned owner design declares `src/classification/membership.rs` at line 481.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Define stable identities and editioned relationships; retain original labels, source perspective and effective validity, even when multiple definitions coexist. Carry membership as a typed element of the classification boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
qualified territorial registers or legacy records
   ↓
Membership scoped evidence
   ↓
reference resolvers
~~~

# Scalability

No semantic limit is imposed on valid membership inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by source namespace, edition and stable reference. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: page candidate lists without exposing unrelated private context. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `UnknownCode`, `Ambiguous`, `SourceUnverified`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `namespace`, `referenceId`, `edition`, `originalCode`, `sourcePerspective`, `validity`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** Territory A appears in fixture association V1 effective only through June. Query July under V1 returns outside the effective window and does not remove historical membership.
