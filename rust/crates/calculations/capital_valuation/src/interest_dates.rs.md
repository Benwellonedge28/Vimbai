# interest_dates.rs

## As built, 2026-12-27

`/calc/interest-between-dates`: interest between two days, in all and for each period it is paid. The way of counting has to be named. Each period is rounded, because each is paid.

| Rule | Where it is tested |
| --- | --- |
| 90 days are not the same for every bank | `ninety_days_are_not_the_same_for_every_bank` |
| A bond pays the same every half year | `a_bond_pays_the_same_every_half_year` |
| Days left over are paid as the contract says | `days_left_over_are_paid_as_the_contract_says` |
| Every digit of a large amount is kept | `every_digit_of_a_large_amount_is_kept` |
| What is not said is asked for | `what_is_not_said_is_asked_for` |
