# configuration/figures.rs

## As built, 2026-12-27

Records that hold bare amounts, such as an asset or a petty cash fund, in a Book whose money may change. `kept(graph, kind)` has the same operations as
the store's own `Records`, and every amount it answers is in the money the Book keeps now.

One table, `AMOUNTS`, says which fields of a kind are amounts. A kind that is not in it is refused by name, so a new kind cannot be read wrongly in
silence. Rates, percentages, days and counts are never in the table.

| Rule | Where it is tested |
| --- | --- |
| A Book that never changed its money keeps its records exactly as they are sent | `a_book_that_never_changed_its_money_keeps_its_records_as_they_are_sent` |
| A record is marked with the money it is written in (`recorded_in`). One without a mark is in the first money. Reading turns the amounts and changes nothing in the store | `reading_turns_the_amounts_and_leaves_the_record_alone` |
| When an amount of an older record is changed, its other amounts are brought to the present money with it, and what was there before is kept under `earlier_figures` | `a_change_of_one_amount_brings_the_others_along_and_keeps_what_was_there` |
| Amounts inside lists and objects are turned, and every digit is kept | `amounts_inside_lists_and_objects_are_turned_and_nothing_is_rounded_away` |
| A kind nobody described is refused once the money has changed | `a_kind_nobody_described_is_refused_once_the_money_has_changed` |

Used by assets, petty cash, appropriations, activity budgets, zero-based budgets and scenarios. A record that is posted together with a journal entry does
not need it: its money is that of the entry, which `foreign_currency/functional_currency.rs` in accounting works out.

Not covered: rolling forecasts, scenario models and sensitivity analyses. Their figures may be money, people or percentages, and the record does not say
which.
