# Figures in questions and answers

## As built, 2026-12-26

How a calculator reads what it is asked and writes its answer. Each group of calculators had its own copy; `market_risk`, `treasury_fx`,
`advisory`, `reporting` and `ifrs` use this one, and the others follow when they move to exact decimals.

| Rule | Where it is tested |
| --- | --- |
| A question is read whole, every digit, or refused | `a_question_is_read_whole_or_refused` |
| A part of nothing is no figure: null, and never zero | `a_part_of_nothing_is_no_figure` |
| A part is from 0 to 1, a percentage from 0 to 100, and a price is not below zero | `a_part_is_never_more_than_the_whole` |
