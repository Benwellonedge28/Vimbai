# numeric/approximation/normal_curve.rs

## As built, 2026-12-26

The bell curve, as two decimals with the true answer between them. It takes the place of `norm_cdf` and `norm_pdf` in `normal.rs`. Nothing uses those any more; they stay
as old names. The sum is made in whole units, rounded outward at each step. When Statistics is built, it uses this and does not make its own.

| Rule | Where it is tested |
| --- | --- |
| The part below a value is known to every place asked for, up to 60 | `the_part_below_a_value_is_known_to_every_place_asked_for` |
| Far out it ends at 0 and at 1 | `far_out_there_is_nothing_left_above_and_nothing_below` |
| The height of the curve | `the_curve_is_as_high_as_published` |
