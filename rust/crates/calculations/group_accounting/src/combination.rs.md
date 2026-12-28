# Typed combination allocation

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Sharing the price of a bought company over what it owns and owes. Exact decimals, answered as text with two decimal places; percentages with one.

| Rule | Where it is tested |
| --- | --- |
| Net assets, goodwill and each asset's part of all the assets | `acquisition_matches_the_service` |
| A price below the net assets is a gain and not goodwill | `a_bargain_purchase_reports_a_gain_instead_of_goodwill` |

Pinned source: [rust/crates/calculations/group_accounting/src/combination.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/combination.rs). Git blob `bc794d3c822b38c0acc8dc7467bdc75df08c947e`.

**Observed at the pin.** acquire derives identified net assets, goodwill and nonnegative bargain, conditionally emits allocation goodwill.

**Implementation and preservation contract.** Preserve typed shape and distinguish suppressed row from computed total. No acquisition or journal proof.

**Acceptance and floor.** Consideration120 assets100 liabilities20 gives modeled goodwill40 regardless row toggle; consideration70 gives bargain10.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Combination legacy behavior and qualified evidence

### Ownership

This file owns the combination interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/group_accounting/src/combination.rs`, line 17. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. acquire derives identified net assets, goodwill and nonnegative bargain, conditionally emits allocation goodwill. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Combination legacy behavior and qualified evidence
   ↓
Combination result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Consideration120 assets100 liabilities20 gives modeled goodwill40 regardless row toggle; consideration70 gives bargain10. Verify legacy compatibility separately and do not report an effect absent owner evidence.
