# Figures in questions and answers

## As built, 2026-12-27

How a calculator reads what it is asked and writes its answer. Each group of calculators had its own copy; `market_risk`, `treasury_fx`,
`advisory`, `reporting`, `ifrs` and `ratios_statements` use this one, and the others follow when they move to exact decimals.

| Rule | Where it is tested |
| --- | --- |
| A question is read whole, every digit, or refused | `a_question_is_read_whole_or_refused` |
| A part of nothing is no figure: null, and never zero | `a_part_of_nothing_is_no_figure` |
| A part is from 0 to 1, a percentage from 0 to 100, and a price is not below zero | `a_part_is_never_more_than_the_whole` |
| A line that was needed and is not there is named, by `Lines` | `a_line_that_was_needed_and_is_not_there_is_named` |
| A count out of a number of things is hundredths with two places, and null when there are none (`percent_of_count`) | `a_company_with_nothing_recorded_has_no_rate` in `rust/crates/domains/compliance/src/regulation.rs` |
| `needed` refuses a figure that was not sent, by name. `or_nothing` is for one that may be left out, such as a cost nobody had | `a_figure_left_out_is_refused_unless_none_was_meant` |
