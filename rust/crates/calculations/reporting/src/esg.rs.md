# ESG heuristic and placeholder ratings

Pinned source: [rust/crates/calculations/reporting/src/esg.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/reporting/src/esg.rs). Git blob `527897415fcb92c24903603d7bf4cb9d391a6e22`.

**Observed at the pin.** report tests environmental <= target, other metrics >= target; absent environmental target defaults infinity; aggregates by count and returns fixed agency strings.

**Implementation and preservation contract.** Keep legacy behavior and flag illustrative ratings. Do not present a fixed string or incidence polarity as validated agency or sustainability data.

**Acceptance and floor.** Identical rating strings across drastically different fixtures; check absent environmental target and documented incident-direction limitation.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Batch 104 readiness rider: Attach measure direction and provenance

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `527897415fcb92c24903603d7bf4cb9d391a6e22`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations evaluates indicators; Reporting labels; external rating authority supplies independent rating.

**Typed input and preconditions:** MetricObservation, Unit, MeasurementMethodRevision, Direction, optional Target and scope-aligned evidence.

**Required result:** Compare exact comparable observations under explicit target direction. Return NotEvaluated for missing target; leave rating unqualified absent matching external evidence.

**Failure/no-effect boundary:** No placeholder ratings represented as verified. Compare only shared period and measurement basis.

**Acceptance cases (NotRun):**

- B104-24-A: Two adverse incidents against target at most one returns MissesTarget.
- B104-24-B: Missing target for a measured count does not return OnTrack or generate an external rating.
