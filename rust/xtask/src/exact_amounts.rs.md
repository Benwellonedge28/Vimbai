# exact_amounts.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`cargo run -p xtask -- safety` fails when Rust code names a binary fraction (`f64`, `f32`, `as_f64`) outside a list of files, each with its reason. The reasons are times in seconds, a driver's own type, and the comparison with the old services. The pipeline already runs `safety`, in `.github/workflows/library-ci.yml`.

| Rule | Where it is tested |
| --- | --- |
| A float in code is found; one in a comment or a text is not | `a_float_in_code_is_found_and_one_in_a_comment_or_a_text_is_not` |
| A file outside the list is reported, and so is a place on the list that has no floats left | `a_file_outside_the_list_is_reported_and_a_place_without_floats_is_as_well` |
| The repository keeps the rule | `the_repository_works_out_every_figure_exactly` |

It looks for names, so a figure read with `seconds` in `rust/crates/adapters/database/src/read.rs` would pass; that reader says it is for times only.
