# Instrument and modeled loss inputs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Financial assets and hedges. Addresses `ifrs-9-classify`, `ifrs-9-sppi-test`, `ifrs-9-business-model`, `ifrs-9-ecl-general`,
`ifrs-9-ecl-simplified` and `ifrs-9-hedge-effectiveness`.

| Rule | Where it is tested |
| --- | --- |
| A good debt expects the loss of a year | `a_good_debt_expects_the_loss_of_a_year` |
| A doubtful one expects the loss of its life, from `lifetime_pd` or from the years to `maturity_date`. It was ten times that of a year before | `a_doubtful_debt_expects_the_loss_of_its_life` |
| A lost one earns interest on what is left | `a_lost_debt_earns_on_what_is_left` |
| A derivative is never kept at cost, and a fair value has to be sent. Every one had gone up by 2% before | `a_derivative_is_never_kept_at_cost` |
| Shares can be kept out of the profit | `shares_can_stay_out_of_the_profit` |
| `forward_looking_factors` multiply the chance of a loss with `include_macroeconomic`. They were not used before | `a_bad_year_raises_the_chance` |
| Every digit is kept | `a_large_asset_keeps_every_digit` |
| Only principal and interest pass the test | `only_principal_and_interest_pass` |
| What is held for trading goes through the profit however often it is sold | `what_is_held_for_trading_goes_through_the_profit` |
| A later loss is worth less today | `a_later_loss_is_worth_less_today` |
| Each age of what customers owe needs its rate. One without was 1% before | `customers_who_are_later_lose_more` |
| A hedge works above 0.8 | `a_hedge_has_to_move_with_what_it_protects` |

Open, for the owner: the standard has no fixed limits for a hedge, so 0.8 and 0.9 are a choice.

Pinned source: [rust/crates/calculations/ifrs/src/instruments.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/instruments.rs). Git blob `8e0c5944060062c087e671ad3e16656578d55633`.

**Observed at the pin.** classify_and_measure derives SPPI label from derivative type and business model from category; stage amounts use Common Money and largest modeled amount drives impairment.

**Implementation and preservation contract.** Preserve stage multipliers and labels. Category and fixed fair-value proxy do not verify instrument facts or authorize posting.

**Acceptance and floor.** Carrying100 with stage3 loss-given-default0.40 yields modeled40, leaves60; compare stages and derivative flag.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Calculate ecl general compatibility boundary

### Ownership

This file owns calculate ecl general existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 349.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate ecl general behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate ecl general compatibility boundary
   ↓
Compatibility reader and independent outcome check
~~~

### Scalability

Page bounded fixture data without inventing a semantic domain cap.

### Determinism

Freeze request scope and edition; preserve source ordering during comparisons.

### Resource safety

Use local fixtures and bounded work, with zero external effects.

### Errors

Keep unsupported scope, missing evidence, incomplete coverage and refused input distinct.

### Serialization

Retain pinned response shape and preserve numeric and identity provenance separately.

### Testing

**Proposed; NotRun.** Retain original calculate ecl general scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.
