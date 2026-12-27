# periods/working_days.rs

## As built, 2026-12-27

`GET` and `POST /accounting/working-days`, `/holidays`, `/open-days`, `/day` and `DELETE /accounting/working-days/{id}`. A day that is asked about comes with the reason, the working days beside it, and the day so many working days later.

| Rule | Where it is tested |
| --- | --- |
| Say the week and the holidays, then ask about a day | `a_business_says_which_days_it_works_and_asks_about_a_day` in `rust/apps/api-server/tests/working_days_http.rs` |
