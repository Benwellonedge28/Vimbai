# Goodwill impairment estimate

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The loss on a business unit worth less than its book value, taken from goodwill first. Exact decimals, answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| The loss and its split | `impairment_matches_the_service` |
| A unit worth more than its book value has no loss | `an_impaired_unit_that_is_worth_more_reports_no_loss` |

Pinned source: [rust/crates/calculations/group_accounting/src/impairment.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/impairment.rs). Git blob `d88f24ebd5f0d93e52f84c6e4e341dcbd8c4fc76`.

**Observed at the pin.** test chooses recoverable amount by TestMethod and floors impairment at zero, applying first to goodwill and remainder to other assets.

**Implementation and preservation contract.** Preserve method and split; do not qualify forecast or post.

**Acceptance and floor.** Carrying100 recoverable70 goodwill20 gives 30 split20/10; recoverable110 gives zero.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Impairment legacy behavior and qualified evidence

### Ownership

This file owns the impairment interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/group_accounting/src/impairment.rs`, line 19. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. test chooses recoverable amount by TestMethod and floors impairment at zero, applying first to goodwill and remainder to other assets. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Impairment legacy behavior and qualified evidence
   ↓
Impairment result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Carrying100 recoverable70 goodwill20 gives 30 split20/10; recoverable110 gives zero. Verify legacy compatibility separately and do not report an effect absent owner evidence.
