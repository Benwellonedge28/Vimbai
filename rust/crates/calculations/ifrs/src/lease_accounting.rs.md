# Lease measurement and schedule

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Leases in full. Addresses `ifrs-16-calculate`, `ifrs-16-lease-liability`, `ifrs-16-renewal-options`, `ifrs-16-variable-lease-payments` and
`ifrs-16-sale-leaseback`; there was none before 2026-12-26. The rate is for a year. It was for one payment before.

| Rule | Where it is tested |
| --- | --- |
| The debt, the part due within a year, the asset and the cost of the first year | `a_lease_is_an_asset_and_a_debt` |
| The payments of a likely extension are owed too, for `renewal_term_years`. It was always two years before, and they were not owed | `a_likely_extension_is_owed_too` |
| A small or short lease costs what is paid in the year, with its changing payments. It was always twelve payments | `a_small_or_short_lease_costs_what_is_paid_in_the_year` |
| `incremental_borrowing_rate` is used for a lease without a rate; it was not used before | `a_lease_without_a_rate_takes_that_of_the_company` |
| The schedule ends at zero, with what is due at the end in the last payment | `every_payment_is_interest_and_debt` |
| Every digit is kept; a lease lasts 1 to 1000 years | `a_large_or_endless_lease` |
| An extension is likely with much to lose, or with some and a rent more than a tenth below the market | `an_extension_is_likely_when_there_is_something_to_lose` |
| Only a payment that follows an index is owed. It was said the other way round before | `only_a_payment_that_follows_an_index_is_owed` |
| A seller who rents back has the gain only on what it gave up. The figures are those of the example that comes with the standard | `a_seller_who_rents_back_earns_on_what_it_gave_up` |
| Without a sale the asset stays and the price is a loan; `transfer_is_sale` has to be sent. A high rent made it a sale before | `without_a_sale_the_price_is_a_loan` |

Pinned source: [rust/crates/calculations/ifrs/src/lease_accounting.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/lease_accounting.rs). Git blob `2b66abec32d10f3036e60d81973ece304bf11d5c`.

**Observed at the pin.** calculate_ifrs16 discounts payments/residual and derives ROU after direct costs and incentives; measure_lease_liability rolls interest and principal.

**Implementation and preservation contract.** Preserve period convention, renewal and exemption branches; measurement is not owning, posting or settlement.

**Acceptance and floor.** Two payments100, zero rate/residual gives liability200; costs20 less incentive5 gives ROU215; principal100 each, interest0.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Calculate ifrs16 compatibility boundary

### Ownership

This file owns calculate ifrs16 existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 119.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate ifrs16 behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate ifrs16 compatibility boundary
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

**Proposed; NotRun.** Retain original calculate ifrs16 scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.
