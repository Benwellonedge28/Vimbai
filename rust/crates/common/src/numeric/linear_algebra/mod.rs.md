# numeric/linear_algebra: shape.rs, matrix.rs, decomposition.rs and solve.rs

## As built, 2026-12-26

Tables of numbers, and several equations solved at once. For example, departments that charge each other for services. All steps use exact fractions; only
the last one gives decimals, with two ends when the digits never end.

This is the only `Matrix`. The statistics part uses it and does not make its own.

| Rule | Where it is tested |
| --- | --- |
| The values have to fill the table, and a table without rows or columns is refused | `the_values_have_to_fill_the_table` |
| Multiplying is exact, and tables that do not fit are refused | `rows_meet_columns` |
| A table too large for the budget is not made | `a_table_too_large_for_the_budget_is_not_made`, `a_split_too_large_for_the_budget_is_refused` |
| A table is split in two parts that multiply back to it exactly | `the_two_parts_multiply_back_to_the_table` |
| Rows that repeat do not count, and rows that nearly repeat do | `rows_that_repeat_do_not_count` |
| One answer is found exactly | `one_answer_is_found_exactly`, `a_third_lies_between_two_decimals` |
| No answer, and more than one answer, are told apart | `a_contradiction_is_not_the_same_as_too_few_equations` |

**Different from the earlier design:** the answer "unresolved" does not exist, because exact fractions always decide. For the same reason there is one way
of splitting a table and no choice of method, and multiplying needs no precision.

The earlier design is in [the work packages](../../../docs/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md), approved by the owner on
2026-12-26. Its examples are among the tests.
