# configuration/economic_events.rs

## As built, 2026-12-30

What happened economically, written down in a Book before anything is posted, through the crate in `rust/crates/common/economic_events`.
An event has the Book's own reference, a kind (an order, a sale, a delivery, an acceptance, money received or paid), the day it happened
and the instant when known, who it was with, its money leg and its goods leg as its kind allows, the sale paid over time it happened
under, and the event it corrects. An amount the kind needs that nobody gave is kept as missing. Goods are counted in a unit of the Units
crate. The same event sent twice is kept once; a different event under a reference already used is kept too and said to conflict.

Read as known on a day, the events written down by then are listed, those a correction replaced are listed apart, and each order shows
how much was delivered, accepted and is still to deliver. Nothing is posted from here. Over HTTP at `/accounting/economic-events`.

| Rule | Where it is tested |
| --- | --- |
| A sale is recorded as events, a repeat adds nothing, and none is posted | `a_sale_is_recorded_as_events_and_none_is_posted` in this file |
| A correction recorded later leaves the earlier reading as it was | `a_correction_recorded_later_leaves_the_earlier_reading_as_it_was` in this file |
| A missing amount stays missing, a rival is kept as a conflict, and wrong events are refused | `a_missing_amount_is_kept_as_missing_and_wrong_events_are_refused` in this file |
| Over HTTP, and another Book sees none of it | `a_sale_is_recorded_as_events_and_nothing_is_posted` in `rust/apps/api-server/tests/economic_events_http.rs` |
