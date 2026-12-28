# Liquidity projection and stress estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Is there enough cash. Addresses `liquidity-forecast`, `liquidity-analyze` and `liquidity-risk-analyze`.

| Rule | Where it is tested |
| --- | --- |
| The days are put in order, and a `net` that does not fit is refused | `cash_is_followed_day_by_day` |
| How long the money lasts, with and without the credit | `how_long_the_money_lasts_with_and_without_the_credit` |
| A loss of revenue is a part of the revenue; the runway is null when the rest still covers the costs | `a_loss_of_revenue_is_part_of_the_revenue` |
| The coverage ratio, with what comes in up to three quarters of what goes out, and the mismatch of each time | `a_bank_shows_what_covers_a_bad_month` |
| `expected_inflows` and a known time are needed | `a_bank_has_to_say_when_and_what_comes_in` |

Open, for the owner: the funding ratio takes 95% of all liabilities as safe and half of all assets as in need of it. Basel III has a table by kind.

Pinned source: [rust/crates/calculations/treasury_fx/src/liquidity.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/liquidity.rs). Git blob `c4619a27b81ae5e3ae56d01096d4a00ac450396c`.

**Observed at the pin.** forecast_liquidity tracks running cash and floor alerts; analyze_liquidity ratios guard denominators, models facilities and revenue stress using costs.

**Implementation and preservation contract.** Keep legacy stress basis and thresholds while forbidding interpretation as verified available funds or regulatory compliance.

**Acceptance and floor.** Minimum cash boundary, current liabilities zero and two cases with different costs but same revenue.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Liquidity compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of liquidity. The pinned source anchor is `rust/crates/calculations/treasury_fx/src/liquidity.rs`, line 9. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. forecast_liquidity tracks running cash and floor alerts; analyze_liquidity ratios guard denominators, models facilities and revenue stress using costs. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Liquidity compatibility and qualified results
   ↓
Scoped liquidity compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Minimum cash boundary, current liabilities zero and two cases with different costs but same revenue. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
