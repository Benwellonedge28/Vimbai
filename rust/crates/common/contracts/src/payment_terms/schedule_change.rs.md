# payment_terms/schedule_change.rs

## As built, 2026-12-30

`reshape` and `Reshape`: a change of terms part-way through a schedule. The instalments already due before the change's day stay as they
were, and the person making the change chooses how the rest of the new price is laid out: caught up in the next instalment, spread equally
over the instalments not yet due, or paid under a new plan from a day on or after the change. Nothing chooses for them. The parts always add
back to the new price; a change that would make an instalment less than nothing, or leave less than what already fell due, is refused.
There was no page for this in the earlier design; `payment_adjustment.rs.md` names the subject without a file.

| Rule | Where it is tested |
| --- | --- |
| A lower price is caught up, spread or paid under a new plan as the person chooses | `a_lower_price_from_april_is_caught_up_spread_or_paid_under_a_new_plan_as_the_person_chooses` in this file |
| A reshape that cannot add up is refused | `a_reshape_that_cannot_add_up_is_refused` in this file |
