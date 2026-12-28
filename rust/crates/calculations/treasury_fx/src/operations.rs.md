# Exact operations rollup with fixed compliance label

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The movements and the cash of a treasury desk. Address `treasury-operations-analyze`.

| Rule | Where it is tested |
| --- | --- |
| A failed payment is counted and not added up; the compliance rate is worked out from `max_single` | `a_failed_payment_moves_nothing` |
| When an alert is given | `an_alert_needs_more_than_the_limit` |
| Another word than inflow or outflow is refused; no limit gives no rate | `a_movement_with_no_direction_is_refused_and_no_limit_is_no_rate` |
| Advice below 1,000,000 of cash | `little_cash_gives_advice` |

Pinned source: [rust/crates/calculations/treasury_fx/src/operations.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/operations.rs). Git blob `81f5ec963ad42395a3beee3dad5e549432d6c916`.

**Observed at the pin.** analyze_treasury_operations totals exact Money inflows/outflows and flags failures/pending; compliance rate fixed .95.

**Implementation and preservation contract.** Keep deterministic totals and distinguish fixed rate from explicitly verified controls, Book state or cash movement.

**Acceptance and floor.** Large exact amount netting and vary failures around threshold while rate remains .95.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Operations compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of operations. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/operations.rs`, line 12. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. analyze_treasury_operations totals exact Money inflows/outflows and flags failures/pending; compliance rate fixed .95. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Operations compatibility and qualified results
   ↓
Scoped operations compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Large exact amount netting and vary failures around threshold while rate remains .95. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
