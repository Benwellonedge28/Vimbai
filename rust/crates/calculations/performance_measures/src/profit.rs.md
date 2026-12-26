# Unrounded profit comparison

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Profit, margin, averages, tax on a profit and two projects side by side. Exact decimals, answered as text. Amounts keep every decimal place they have; a margin, an average and a tax have two.

| Rule | Where it is tested |
| --- | --- |
| Profit and margin; without revenue the margin is 0 | `profit_matches_the_service` |
| The average over the years; zero years are refused | `average_accounting_profit_matches_the_service` |
| Long amounts keep every digit | `long_amounts_keep_every_digit` |

The tax is rounded to the cent before it is taken off, so profit and tax add up. The tax and the comparison of two projects have no test.

Pinned source: [rust/crates/calculations/performance_measures/src/profit.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/profit.rs). Git blob `a02aa8cd154a6cfc450ad20d49e9b8cff50207e4`.

**Observed at the pin.** calculate computes revenue minus costs and margin for positive revenue; cash-flow difference, average profits, tax-rate input and two-project comparison are distinct helpers.

**Implementation and preservation contract.** Preserve unrounded legacy f64 results and denominator/empty guards. This is neither a posted result, qualified tax liability, nor a recommendation based on provenance.

**Acceptance and floor.** 100 minus72 returns profit28 with existing ratio; zero revenue, empty averaging and tie comparison tested independently.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Profit legacy behavior and qualified evidence

### Ownership

This file owns the profit interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/performance_measures/src/profit.rs`, line 17. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. calculate computes revenue minus costs and margin for positive revenue; cash-flow difference, average profits, tax-rate input and two-project comparison are distinct helpers. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Profit legacy behavior and qualified evidence
   ↓
Profit result reader and synthetic compatibility harness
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

**Proposed; NotRun.** 100 minus72 returns profit28 with existing ratio; zero revenue, empty averaging and tie comparison tested independently. Verify legacy compatibility separately and do not report an effect absent owner evidence.
