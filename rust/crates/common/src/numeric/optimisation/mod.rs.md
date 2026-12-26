# numeric/optimisation: objective.rs, constraints.rs, termination.rs and search.rs

## As built, 2026-12-26

The smallest or largest answer of a formula, within conditions. For example, the cheapest order size. The search cuts the ranges into parts and leaves out
those that cannot hold the best answer. So "best" is proven, also when a formula has several valleys.

It suits a few numbers at a time. Each further number makes the search much longer; the budget stops it.

| Rule | Where it is tested |
| --- | --- |
| The formula is worked out at a point, and a point outside it is an error | `the_formula_is_worked_out_at_a_point`, `a_point_outside_the_formula_is_an_error` |
| A condition is met, broken or unclear. There is no margin | `a_range_across_the_limit_is_neither_met_nor_broken`, `one_broken_condition_breaks_them_all` |
| Each reason to stop has its own name, and only one of them says the answer is found | `each_reason_to_stop_has_its_own_name` |
| An empty budget is an error and never an answer | `having_nothing_to_spend_is_never_an_answer`, `an_empty_budget_or_a_wrong_start_gives_no_answer` |
| The lowest point is found inside the range and at its end | `the_lowest_point_is_found_inside_and_at_the_end`, `a_condition_moves_the_best_point` |
| The deeper of two valleys is found. Stopped early, the answer is only a candidate | `the_deeper_of_two_valleys_is_found` |
| The largest answer of two numbers | `the_largest_of_two_numbers_together` |
| Conditions that contradict each other are proven to | `conditions_that_contradict_each_other_are_proven_to` |
| Not finding a point is not called impossible | `a_condition_no_cut_hits_is_not_called_impossible` |

**Different from the earlier design:** a formula takes a range for each number instead of a point, because only that gives a proof. There is one method, so
none is chosen. The precision is part of the tolerance.

The earlier design is in [the work packages](../../../docs/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md), approved by the owner on
2026-12-26. Its examples are among the tests.
