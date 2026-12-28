# Annual report checklist compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

An annual report. Address `annual-report-prepare`.

| Rule | Where it is tested |
| --- | --- |
| One part that is not finished holds the report; only a required one is outstanding | `a_part_that_is_not_finished_holds_the_report` |
| An opinion other than unqualified is written beside the status | `the_opinion_of_the_auditor_is_written_beside_the_status` |
| Filings are found by their exact names | `filings_are_found_by_their_exact_names` |
| The deadlines are 3, 4 and 6 months after the end of the year, which is 31 December unless `year_end` was sent. They were before it | `the_deadlines_come_after_the_end_of_the_year` |
| A report without parts is not ready | `a_report_without_parts_is_not_ready` |

Pinned source: [rust/crates/calculations/reporting/src/annual.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/annual.rs). Git blob `39ab84c48f379dfe73038054a694714a259632ae`.

**Observed at the pin.** prepare_annual_report calculates section completion and regulatory/deadline metadata; pending sections control ready state and non-unqualified opinion is only a note.

**Implementation and preservation contract.** Preserve compatibility status but require independent opinion and applicable filing decision before qualifying readiness.

**Acceptance and floor.** All sections completed plus non-unqualified opinion retains note distinct from pending-section case; no file submitted.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Distinguish assembled annual packet from release authorization

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `39ab84c48f379dfe73038054a694714a259632ae`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Reporting assembles; Accounting supplies authorization; external authorities own acknowledgments.

**Typed input and preconditions:** ReportRevision, RequiredSectionSet at policy revision, SectionDigests, DecisionScope and AuditEvidenceRef.

**Required result:** Derive completeness from exact expected IDs and all evidence bound to revision. Audit opinion remains its own typed fact; filing is a separate external outcome.

**Failure/no-effect boundary:** An assembled view, a deadline string or attached opinion cannot grant approval or prove a filing. Keep pinned behavior for compatibility views.

**Acceptance cases (NotRun):**

- B104-04-A: A required note is missing: assembly can produce a draft but the release predicate fails.
- B104-04-B: An opinion bound to previous revision cannot authorize a replacement publication, even if display periods coincide.


## Annual compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of annual. The pinned source anchor is `rust/crates/calculations/reporting/src/annual.rs`, line 11. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. prepare_annual_report calculates section completion and regulatory/deadline metadata; pending sections control ready state and non-unqualified opinion is only a note. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Annual compatibility and qualified results
   ↓
Scoped annual compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: All sections completed plus non-unqualified opinion retains note distinct from pending-section case; no file submitted. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
