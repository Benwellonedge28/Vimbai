# Inventory valuation estimator

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Stock valued by first in first out, last in first out, or average. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| An amount sent as text is read like a number. It was taken for zero before 2026-12-26 | `an_amount_sent_as_text_is_read_and_one_that_cannot_be_read_is_refused` |
| An amount that cannot be read is refused | `an_amount_sent_as_text_is_read_and_one_that_cannot_be_read_is_refused` |
| A quantity sent as text is read, and a quantity with a fraction is refused. Both counted as zero before 2026-12-26 | `a_count_sent_as_text_is_read_and_a_fraction_is_refused` |

Pinned source: [rust/crates/calculations/performance_measures/src/inventory.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/inventory.rs). Git blob `40d3d29c5a45b36d465ceb8affb33968815a8697`.

**Observed at the pin.** calculate orders dated purchases, handles FIFO/LIFO/weighted average; JSON decoder defaults method to weighted average and uses Money internally in value path with legacy f64 output.

**Implementation and preservation contract.** Preserve current opening-layer order, defaults and rounding; this is no stock writer and output not approved accounting method. Do not present legacy float output as exact journal evidence.

**Acceptance and floor.** Use two dated one-unit layers at 2.50 and 3.25 and one sold; each method picks or averages different value; preserve JSON invalid/missing-input baseline separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Inventory legacy behavior and qualified evidence

### Ownership

This file owns the inventory interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/performance_measures/src/inventory.rs`, line 16. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. calculate orders dated purchases, handles FIFO/LIFO/weighted average; JSON decoder defaults method to weighted average and uses Money internally in value path with legacy f64 output. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Inventory legacy behavior and qualified evidence
   ↓
Inventory result reader and synthetic compatibility harness
~~~

### Scalability

No semantic limit is imposed on scoped rows. Return capacity or incomplete state rather than silently truncate.

### Determinism

Freeze input edition, identity, applicable units and deterministic ordering at the owner boundary.

### Resource safety

Use safe Rust and bounded work; preserve prior authoritative records on error, stop or unavailable dependencies.

### Errors

Distinguish missing evidence, incompatible inputs, incomplete coverage and dependency unavailable.

### Serialization

Retain the current wire shape for compatibility; keep qualification and provenance explicit and distinguish missing from verified zero.

### Testing

**Proposed; NotRun.** Use two dated one-unit layers at 2.50 and 3.25 and one sold; each method picks or averages different value; preserve JSON invalid/missing-input baseline separately. Verify legacy compatibility separately and do not report an effect absent owner evidence.
