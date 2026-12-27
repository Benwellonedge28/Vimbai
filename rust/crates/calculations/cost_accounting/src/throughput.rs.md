# Greedy throughput constraint estimate

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `throughput-accounting-analyze`.

| Rule | Where it is tested |
| --- | --- |
| What earns the most in a minute comes first, in whole units | `the_most_in_a_minute_comes_first` |
| Minutes left over go to the next product | `minutes_left_over_go_to_the_next` |
| What costs more than its price is not made | `what_costs_more_than_its_price_is_not_made` |
| The minutes have to be sent; they were 480 when nobody said | `the_minutes_have_to_be_sent` |

Pinned source: [rust/crates/calculations/cost_accounting/src/throughput.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/throughput.rs). Git blob `a765a6fd821af69e610091a718ca2e55ec71b3b0`.

**Observed at the pin.** analyze_throughput ranks per constraint minute, allocates eligible demand greedily against capacity and reports contribution, operating expense, profit, ROI/utilization with guards.

**Implementation and preservation contract.** Keep ranking and zero-time behavior; no production-plan or reservation authority.

**Acceptance and floor.** Two products different ranks, limited minutes, idle utilization and zero-time guard.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Throughput compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of throughput. The pinned source anchor is `rust/crates/calculations/cost_accounting/src/throughput.rs`, line 10. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. analyze_throughput ranks per constraint minute, allocates eligible demand greedily against capacity and reports contribution, operating expense, profit, ROI/utilization with guards. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Throughput compatibility and qualified results
   ↓
Scoped throughput compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Two products different ranks, limited minutes, idle utilization and zero-time guard. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
