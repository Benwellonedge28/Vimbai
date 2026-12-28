# Budget versus actual sign and rounding

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The difference between what was planned and what happened. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Less cost than planned is a gain, and so is more income | `cost_variance_signs` |
| The difference in sales is split into price and quantity | `sales_variance_matches_python` |

Pinned source: [rust/crates/calculations/variance/src/generic.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/variance/src/generic.rs). Git blob `4947045ea28f4d6e39b6a6f7aa682d0554b767ca`.

**Observed at the pin.** cost_variance uses budget−actual for Cost, actual−budget for Revenue, with py_round2. revenue_variance separates actual-price at actual quantity and volume at standard price.

**Implementation and preservation contract.** Preserve signs, shared round function and output fields. Cross-consumer corrected semantics require explicit version; no ledger action.

**Acceptance and floor.** Budget100 actual110 yields −10 cost, +10 revenue; AP11 SP10 AQ12 SQ10 gives 12 price and 20 volume.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Generic legacy behavior and qualified evidence

### Ownership

This file owns the generic interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/variance/src/generic.rs`, line 18. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. cost_variance uses budget−actual for Cost, actual−budget for Revenue, with py_round2. revenue_variance separates actual-price at actual quantity and volume at standard price. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Generic legacy behavior and qualified evidence
   ↓
Generic result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Budget100 actual110 yields −10 cost, +10 revenue; AP11 SP10 AQ12 SQ10 gives 12 price and 20 volume. Verify legacy compatibility separately and do not report an effect absent owner evidence.
