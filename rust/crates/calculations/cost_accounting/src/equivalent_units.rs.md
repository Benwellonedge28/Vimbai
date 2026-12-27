# Equivalent-unit cost models

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `equivalent-units-calculate`, new on 2026-12-27.

| Rule | Where it is tested |
| --- | --- |
| The average shares all the money | `the_average_takes_all_the_money_there_is` |
| First in, first out: the finished goods keep what was spent on them before | `first_in_first_out_keeps_the_money_spent_before` |
| Finished and unfinished goods together are all the money, to the cent | `first_in_first_out_keeps_the_money_spent_before` |
| Money without any work is null | `money_without_any_work_is_not_shared_out` |
| A part of a unit is from 0 to 1, and nothing is below zero | `more_than_whole_or_less_than_nothing_is_refused` |

Pinned source: [rust/crates/calculations/cost_accounting/src/equivalent_units.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/equivalent_units.rs). Git blob `aa39d97705a2a24c8100af224fe3b26f44a1edf9`.

**Observed at the pin.** Separates materials/conversion; weighted average blends opening costs, FIFO isolates current; zero equivalent denominator gives zero rate.

**Implementation and preservation contract.** Keep legacy float allocation, no stock or posting authority.

**Acceptance and floor.** Weighted fixture material50000/11000 conversion4.2; FIFO4.5 and40000/9600; zero denominator independently.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Equivalent units compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of equivalent units. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/equivalent_units.rs`, line 10. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Separates materials/conversion; weighted average blends opening costs, FIFO isolates current; zero equivalent denominator gives zero rate. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Equivalent units compatibility and qualified results
   ↓
Scoped equivalent units compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Weighted fixture material50000/11000 conversion4.2; FIFO4.5 and40000/9600; zero denominator independently. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
