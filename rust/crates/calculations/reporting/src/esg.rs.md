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


## Esg compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of esg. The pinned source anchor is `rust/crates/calculations/reporting/src/esg.rs`, line 16. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. report tests environmental <= target, other metrics >= target; absent environmental target defaults infinity; aggregates by count and returns fixed agency strings. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Esg compatibility and qualified results
   ↓
Scoped esg compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Identical rating strings across drastically different fixtures; check absent environmental target and documented incident-direction limitation. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
