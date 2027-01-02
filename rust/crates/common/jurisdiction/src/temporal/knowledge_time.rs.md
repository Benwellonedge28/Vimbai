## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`KnownPeriod`: the day a revision was recorded and the day another replaced it.

| Rule | Where it is tested |
| --- | --- |
| A revision that was replaced is not what is known now | `a_change_is_neither_known_before_it_is_recorded_nor_in_effect_before_its_day` in `temporal/temporal_query.rs` |

<!-- Knowledge time scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns **knowledge time** for `jurisdiction/temporal`. Planned target `src/temporal/knowledge_time.rs` appears in the [pinned design](../../JURISDICTION-DESIGN.md) at source line 881; no existing source is replaced. The pinned owner design declares `src/temporal/knowledge_time.rs` at line 881.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Separate effective date, source publication, and operator knowledge time. Preserve history when applying new editions or successor links. Carry knowledge time as a typed element of the temporal boundary; distinguish absent data, explicit values and failed qualification.

# Integration

~~~text
source publications and historical snapshots
   ↓
Knowledge time scoped evidence
   ↓
historical reporting and specialist owners
~~~

# Scalability

No semantic limit is imposed on valid knowledge time inputs. Bound memory, CPU and I/O under selected resource policy and preserve explicit progress for multi-item requests.

# Determinism

Order by effective, publication and knowledge time separately. Pin input context and editions at entry; retry cannot substitute current reference data.

# Resource safety

Use safe Rust and enforce these resource rules: bound temporal lookup and disclose only authorized metadata. Cancellation and exhaustion may not alter a canonical record.

# Errors

Return `ConflictingClaims`, `UnknownAsOf`, `UnqualifiedSource`, `BudgetExceeded` as applicable; no fallback fabricates an authorized or verified value.

# Serialization

Version the relevant boundary fields `claimId`, `perspectiveId`, `effectivePeriod`, `publishedAt`, `knownAt`, `evidenceRef`. Exact quantities use a lossless representation. Preserve original source references and unknown statuses without leaking restricted data through diagnostics.

# Testing

**Proposed; NotRun.** A fixture says new regional grouping effective June 1 and is only observed June 5. Query June 3 knowledge snapshot does not show that later observation; date conflict is retained.
