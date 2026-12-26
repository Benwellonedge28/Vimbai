# numeric/differentiation: scalar.rs, gradient.rs, jacobian.rs and hessian.rs

## As built, 2026-12-26

How fast an answer changes when a number that goes in changes. For example, how much a loan loses in value when the interest rises. The answer comes
with two ends, and is exact when its digits end in time.

A formula is written with `Dual`, a number that carries its own rate of change. Nothing is estimated from two values close together.

| Rule | Where it is tested |
| --- | --- |
| The rate of a square at 3 is 6 | `the_rate_of_a_square_at_three_is_six` |
| A size without its sign has no rate at zero, and is refused there | `a_size_has_no_rate_at_zero` |
| A value today falls when the interest rises | `a_value_today_falls_when_the_interest_rises` |
| Dividing by zero, or an empty budget, gives no rate | `dividing_by_nothing_and_an_empty_budget_give_no_rate` |
| Each rate stands where its number stood | `each_rate_stands_where_its_number_stood` |
| With several answers, answers are rows and inputs are columns | `answers_go_down_and_inputs_go_across` |
| A function that changes its number of answers is refused | `a_function_that_changes_its_number_of_answers_is_refused` |
| How the rates change is worked out for each pair by itself | `mixed_changes_are_worked_out_too`, `a_division_bends_and_a_corner_has_no_answer` |

**Different from the earlier design:** a formula is a Rust function and not a trait, as in `solve_root`. The value inside a `Dual` cannot be read, so a
formula cannot take two different paths.

**Not here yet:** exponentials, logarithms and roots inside a formula. They need ends that are carried through every step.

The earlier design is in [the work packages](../../../docs/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md), approved by the owner on
2026-12-26. Its examples are among the tests.
