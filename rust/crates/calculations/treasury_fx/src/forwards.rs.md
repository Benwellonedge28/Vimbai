# Forward book compatibility metrics

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What forward contracts are worth. Address `forward-contracts-analyze`. Each contract needs `years_to_delivery`.

| Rule | Where it is tested |
| --- | --- |
| A contract is compared with the rate that would be agreed today for the same day | `a_contract_is_compared_with_the_forward_rate_of_today` |
| `hedge_ratio` is how much of `exposure_amount` is covered, and null without it | `the_hedge_ratio_is_how_much_of_the_exposure_is_covered` |
| All contracts of a request are in one pair | `two_pairs_cannot_share_one_rate` |

Pinned source: [rust/crates/calculations/treasury_fx/src/forwards.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/forwards.rs). Git blob `0ee19b7f632daf0205f445b911e1ca4d88e5e218`.

**Observed at the pin.** analyze_forward_contracts uses notional times forward-minus-spot, half-year sensitivity; delta repeats value; hedge_ratio absolute net mark over notional.

**Implementation and preservation contract.** Keep assumptions and labels distinct from authoritative valuation or coverage.

**Acceptance and floor.** Offsetting +250000 and −250000, zero-notional ratio and delta/value parity.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Forwards compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of forwards. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/forwards.rs`, line 15. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. analyze_forward_contracts uses notional times forward-minus-spot, half-year sensitivity; delta repeats value; hedge_ratio absolute net mark over notional. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Forwards compatibility and qualified results
   ↓
Scoped forwards compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Offsetting +250000 and −250000, zero-notional ratio and delta/value parity. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
