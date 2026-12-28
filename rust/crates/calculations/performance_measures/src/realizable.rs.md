# Net realizable and residual estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Net realizable value, scrap value and residual value. Exact decimals, answered as text with two decimal places; a net realizable value keeps every place it has.

| Rule | Where it is tested |
| --- | --- |
| An amount that cannot be read is refused | `an_amount_sent_as_text_is_read_and_one_that_cannot_be_read_is_refused` |
| Long amounts keep every digit | `long_amounts_keep_every_digit` |

Pinned source: [rust/crates/calculations/performance_measures/src/realizable.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/realizable.rs). Git blob `dbeb1ed9ad9290453089ea6afdf46efea6dd78a1`.

**Observed at the pin.** Provides net_realizable_value, scrap_value, residual_value, inventory_nrv and compare_cost_nrv and JSON adapters using Common Money internally for subtractions.

**Implementation and preservation contract.** Treat estimate as a distinct candidate. Keep current conversion/output and defaults; qualified write-down needs separate evidence, policy and ledger. No market-price claim.

**Acceptance and floor.** 100 proceeds less10 finishing and5 selling gives modeled NRV85; cost90 indicates a 5 shortfall under comparison; no effect.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


## Realizable compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of realizable. The pinned source anchor is `rust/crates/calculations/performance_measures/src/realizable.rs`, line 15. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. Provides net_realizable_value, scrap_value, residual_value, inventory_nrv and compare_cost_nrv and JSON adapters using Common Money internally for subtractions. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Realizable compatibility and qualified results
   ↓
Scoped realizable compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: 100 proceeds less10 finishing and5 selling gives modeled NRV85; cost90 indicates a 5 shortfall under comparison; no effect. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
