## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `KnownPeriod` in `temporal/knowledge_time.rs`; the day a source published something is written in the source itself.

<!-- Publication time scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns **publication time** for `jurisdiction/temporal`. Planned target `src/temporal/publication_time.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 880; no existing source is replaced. The pinned owner design declares `src/temporal/publication_time.rs` at line 880.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Separate effective date, source publication, and operator knowledge time. Preserve history when applying new editions or successor links. Qualify publication time with source clock or calendar and as-of cutoff, with no implicit system-date fallback.

# Integration

~~~text
source publications and historical snapshots
   ↓
Publication time scoped evidence
   ↓
historical reporting and specialist owners
~~~

# Scalability

No semantic limit is imposed on valid publication time inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** One source publishes June 1 with effective scope beginning July 1. A June 15 request records publication but not temporal applicability; missing claimed effective date remains unresolved.
