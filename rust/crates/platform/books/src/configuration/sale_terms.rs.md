# configuration/sale_terms.rs

## As built, 2026-12-29

The terms of a sale paid over several months, kept by the Book as revisions of a contract in `rust/crates/common/contracts`. The Book is
the seller and gives each sale its own number. A revision names the buyer, what is sold, the price in a currency Vimbai knows or the Book
keeps, how many instalments, how many months apart and the day the first falls due, and, when the sale names one, the place whose law
governs it by its two letters. A second statement under the same number is the next revision from a day; what it leaves out keeps the
earlier terms, and it may not govern from before the revision it follows. Every revision keeps the day it was recorded. When some
instalments fell due before the change's day, the change waits for `reshape`: `catch_up`, `spread` or `new_plan`, chosen by the person
making it; those instalments stay as they were, and the schedule of a revision is worked out from the first revision through each change
in turn.

A sale read on a day, as known on another, gives the terms that govern that day, each instalment with its day, its amount and whether it
is due, the total due so far and still to fall due, and every revision recorded by then. It says nothing about what was paid. Over HTTP at
`/accounting/sale-terms` (`GET` lists every sale, or one with `number`, `date` and `known_on`; `POST` records terms or a revision).

| Rule | Where it is tested |
| --- | --- |
| Six instalments fall due month by month and add up to the price | `a_sale_over_six_months_falls_due_month_by_month_and_adds_up_to_the_price` in this file |
| An amendment from April leaves earlier months and earlier readers as they were | `an_amendment_from_april_leaves_the_earlier_months_and_earlier_readers_as_they_were` in this file |
| A change after instalments fell due waits for the person to choose how the rest is reshaped | `a_change_after_instalments_fell_due_waits_for_the_person_to_choose_how_the_rest_is_reshaped` in this file |
| Terms that cannot be kept are refused | `terms_that_cannot_be_kept_are_refused` in this file |
| Over HTTP: stated, refused, amended, read on a day, and another Book sees none of it | `a_sale_over_six_months_is_stated_amended_and_read_as_it_was_known` in `rust/apps/api-server/tests/sale_terms_http.rs` |
