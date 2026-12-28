# Segment threshold estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The report on the parts of a business. Address `segment-reporting-report`.

| Rule | Where it is tested |
| --- | --- |
| A tenth of the revenue, the results or the assets is enough | `a_tenth_of_anything_is_enough` |
| A profit is compared with all profits or all losses, whichever is more. It was with what was left of the two before | `a_profit_is_compared_with_the_profits_or_the_losses` |
| Those reported need three quarters of the revenue from customers; one without its own figures is not reported | `those_reported_need_three_quarters_of_the_customers` |
| The segments add up to the whole, to the last digit | `the_segments_add_up_to_the_whole` |
| A figure that is not there is refused | `a_figure_that_is_not_there_is_refused` |

Pinned source: [rust/crates/calculations/ifrs/src/segments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/segments.rs). Git blob `cc6160b0b0c092810d3e26cfb75b457c64f3bb1f`.

**Observed at the pin.** report_segments tests inclusive 10 percent revenue/absolute profit relative to net total/asset and reconciles supplied rows.

**Implementation and preservation contract.** Preserve denominator and guard semantics without classifying customer reporting obligations from calculation alone.

**Acceptance and floor.** Exactly10 versus below; test losing segment numerator and offset profit/loss/empty list.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Report segments compatibility boundary

### Ownership

This file owns report segments existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 95.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned report segments behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Report segments compatibility boundary
   ↓
Compatibility reader and independent outcome check
~~~

### Scalability

Page bounded fixture data without inventing a semantic domain cap.

### Determinism

Freeze request scope and edition; preserve source ordering during comparisons.

### Resource safety

Use local fixtures and bounded work, with zero external effects.

### Errors

Keep unsupported scope, missing evidence, incomplete coverage and refused input distinct.

### Serialization

Retain pinned response shape and preserve numeric and identity provenance separately.

### Testing

**Proposed; NotRun.** Keep the existing report segments fixture at a fixed scope, then remove one required mocked source from an otherwise matching result. Verify incomplete scope is labelled and does not become a completed empty result.
