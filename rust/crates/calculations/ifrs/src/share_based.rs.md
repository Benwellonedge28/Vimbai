# Grant measurement modeling

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Shares and options given to staff. Addresses `ifrs-2-calculate`, `ifrs-2-fair-value-equity-instruments`, `ifrs-2-performance-condition`,
`ifrs-2-modification` and `ifrs-2-group-transaction`.

| Rule | Where it is tested |
| --- | --- |
| A grant is charged over the years it is earned, from `grant_date` to `reporting_date`. The charge so far was always two years before | `a_grant_is_charged_over_the_years_it_is_earned` |
| `expected_forfeiture` and `expensed_before` are those of the caller. One in twenty was always taken to leave | `staff_who_leave_and_a_charge_already_made_are_taken_from_the_request` |
| A grant that is earned is not charged again | `a_grant_that_is_earned_is_not_charged_again` |
| What is paid in money is owed as it is earned, at its fair value on the day of the report. It was always half before | `what_is_paid_in_money_is_owed_as_it_is_earned` |
| Only options worth using add shares; those paid in money add none | `only_options_worth_using_add_shares` |
| A grant that cannot be right is refused by name, and a large one keeps every cent | `a_grant_that_cannot_be_right_is_refused_by_name`, `a_large_grant_keeps_every_cent` |
| The price the staff pay is in the value, by Black and Scholes. It was not before | `the_price_the_staff_pay_is_in_the_value` |
| A dividend lowers the value | `a_dividend_lowers_the_value` |
| `lookback` and `barrier` have their own price, from `treasury_fx`, for a share without a dividend. They were the usual one times 1.2 and 0.8 | `a_special_option_has_its_own_price` |
| A target is followed to the end of its own period. Every period was three years before | `a_target_is_followed_to_the_end_of_its_own_period` |
| A target on the share price does not lower the charge | `a_target_on_the_share_price_does_not_lower_the_charge` |
| More value and more options are charged over the time left. The number of options was not used before | `more_value_and_more_options_are_charged_over_the_time_left` |
| A change never lowers the charge | `a_change_never_lowers_the_charge` |
| A shorter time, and options taken away, are charged at once | `a_shorter_time_and_options_taken_away_are_charged_at_once` |
| The other owners carry `nci_percentage`. It was always a tenth before | `the_other_owners_carry_their_own_part` |

`probability_weight` is no longer read: it counted the same chance a second time.

Pinned source: [rust/crates/calculations/ifrs/src/share_based.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/share_based.rs). Git blob `62d9b81087b6c0b6a5b4d4bba241368e82ec53af`.

**Observed at the pin.** calculate_share_based_payment distinguishes cash and equity, floors cash intrinsic at zero and guards zero or at/above exercise dilution; fair value calculation floats and rounds.

**Implementation and preservation contract.** Preserve grant and precision boundary, no grant approval, legal obligation or settlement from model.

**Acceptance and floor.** Above-spot exercise yields zero cash intrinsic, at-the-money gives no dilution; pin final cents separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Calculate share based payment compatibility boundary

### Ownership

This file owns calculate share based payment existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 138.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate share based payment behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate share based payment compatibility boundary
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

**Proposed; NotRun.** Retain original calculate share based payment scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.
