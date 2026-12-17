# Segment threshold estimates

Pinned source: [rust/crates/calculations/ifrs/src/segments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/segments.rs). Git blob `cc6160b0b0c092810d3e26cfb75b457c64f3bb1f`.

**Observed at the pin.** report_segments tests inclusive 10 percent revenue/absolute profit relative to net total/asset and reconciles supplied rows.

**Implementation and preservation contract.** Preserve denominator and guard semantics without classifying customer reporting obligations from calculation alone.

**Acceptance and floor.** Exactly10 versus below; test losing segment numerator and offset profit/loss/empty list.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
