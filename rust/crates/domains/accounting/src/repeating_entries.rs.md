# repeating_entries.rs

## As built, 2026-12-27

Entries that come back by themselves, such as the rent: `/accounting/repeating-entries`, `/post`, `/{id}/skip` and `/{id}/stop`. Each is posted once, because its reference names it and the journal refuses the same reference again. What cannot be posted waits with its reason. A Book with a protected journal cannot have them yet.

| Rule | Where it is tested |
| --- | --- |
| Rent is posted on its day every month and never twice, also when nobody looked for two months | `rent_is_posted_on_its_day_every_month_and_never_twice` |
| One that was reversed is not posted again | `one_that_was_reversed_is_not_posted_again` |
| It ends when it was told to | `it_ends_when_it_was_told_to` |
| The last day of a month is only kept when that was chosen | `the_last_day_of_a_month_is_only_kept_when_that_was_chosen` |
| A day of rest is kept or moved | `a_day_the_business_is_closed_is_kept_or_moved` |
| One can be left out and all can be stopped | `one_can_be_left_out_and_all_can_be_stopped` |
| One in a closed month waits and the others are posted | `one_in_a_closed_month_waits_and_the_others_are_posted` |
| A period is told what still waits in it | `a_period_is_told_what_still_waits_in_it` |
| What cannot be is refused when it is written down | `what_cannot_be_is_refused_when_it_is_written_down` |
| Amounts in a money the Book no longer keeps are not posted | `amounts_in_a_money_the_book_no_longer_keeps_are_not_posted` |
