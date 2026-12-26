# Contract and relative-price allocation

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

When a price becomes revenue. Addresses `ifrs-15-recognize`, `ifrs-15-variable-consideration`, `ifrs-15-standalone-selling-price`,
`ifrs-15-progress-measurement`, `ifrs-15-customer-options` and `ifrs-15-modification`.

| Rule | Where it is tested |
| --- | --- |
| The price is shared by what each promise costs alone, and earned as the promises are kept | `a_price_is_shared_and_earned_as_the_promises_are_kept` |
| A promise kept at one moment is not earned before; without `billed` nothing is said about what is owed | `a_promise_kept_at_once_is_not_earned_before` |
| What is owed to customers is counted once for each contract | `two_contracts_are_each_counted_once` |
| The whole price is shared, with what is uncertain, goods in exchange, money to the customer and interest. Only the fixed price was before | `the_whole_price_is_shared` |
| A customer who will not pay brings no revenue, and what was not said is named. Every chance was 0.95 before | `a_customer_who_will_not_pay_brings_no_revenue` |
| A progress above the whole, and a promise that was not sent, are refused | `what_cannot_be_right_is_refused_by_name` |
| Every digit is shared | `a_large_price_is_shared_to_the_last_cent` |
| Two outcomes take the likely one, and many the average | `two_outcomes_take_the_likely_one_and_many_the_average` |
| A price that can be seen comes first | `a_price_that_can_be_seen_comes_first` |
| A delivery is measured by what was delivered. It was half done before unless its name had "units" in it | `a_delivery_is_measured_by_what_was_delivered` |
| Work is measured by its cost, or by its hours when no costs were sent. The two were averaged before | `work_is_measured_by_its_cost_or_else_by_its_hours` |
| A right to buy later is worth less today, by `years_to_exercise` | `a_right_to_buy_later_is_worth_less_today` |
| A change is earned now, later, or in its own contract; `remaining_goods_distinct` has to be sent | `a_change_is_earned_now_later_or_in_its_own_contract` |

Known limit: a part of the sales of a licence is only revenue when the sales were made; the caller has to leave it out until then.

Pinned source: [rust/crates/calculations/ifrs/src/revenue.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/revenue.rs). Git blob `6a8ea2b7a39b2cc8654391686035a8638e478d8c`.

**Observed at the pin.** recognize_revenue links obligations to supplied contract, allocates Money by relative standalone prices and models missing progress zero and collection probability0.95.

**Implementation and preservation contract.** Keep numeric treatment and relationships; supplied progress is not verified fulfilment or posted revenue.

**Acceptance and floor.** Transaction90 with standalone60 and30 allocates60 and30; zero/absent progress not satisfied; use large exact amounts.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Calculate ssp allocation compatibility boundary

### Ownership

This file owns calculate ssp allocation existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 391.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate ssp allocation behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate ssp allocation compatibility boundary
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

**Proposed; NotRun.** Retain original calculate ssp allocation scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.
