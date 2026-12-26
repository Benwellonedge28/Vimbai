# Payroll calendar: `src/payroll_calendar`

Not built. Every test is **NotRun**. This page specifies every file in the folder except `calendar_reference.rs` and `cutoffs.rs`, which have their own.
Governed by [the master design](../../PAYROLL-DESIGN.md), section 26.

## Purpose and scope

The pay periods of a year and the day each is paid. Working days, holidays and date arithmetic belong to Common; this folder only says how a payroll
uses them.

## Files

| File | What it does |
| --- | --- |
| `mod.rs` | Declares the files. No logic. |
| [`calendar_reference.rs`](calendar_reference.rs.md) | Which Common calendar and which edition of it. |
| `frequency.rs` | The kinds below, and one function: the periods between two dates. |
| `daily.rs` | Each day is a period. |
| `weekly.rs` | Seven days from a stated weekday. |
| `fortnightly.rs` | Fourteen days counted from a stated first day, so the count never restarts at new year. |
| `semi_monthly.rs` | The 1st to the 15th, and the 16th to the last day. |
| `monthly.rs` | From a stated day to the day before it in the next month. The 1st gives calendar months. |
| `quarterly.rs` | Three of the monthly periods. |
| `annual.rs` | Twelve of the monthly periods. |
| `irregular.rs` | Periods listed by hand. |
| [`cutoffs.rs`](cutoffs.rs.md) | The last moment hours and changes are taken for a period. |
| `scheduled_dates.rs` | The day people are paid, moved to the working day before or after when it falls on a day off. |

## Rules

- Periods of one calendar never overlap and leave no gap. `irregular.rs` checks this for periods typed by hand.
- A period includes its first and last day.
- When a month has no such day (the 31st), its last day is used, and the next period starts the day after.
- Editing a calendar makes a new edition. Periods already used by a run keep the old one.
- A pay run is stated by calendar month today. Until this folder is built, `payroll_runs` accepts only `YYYY-MM`.

## Errors

`PeriodsOverlap(first, second)`, `GapBetween(first, second)`, `NoWorkingDayNear(date)`, `CalendarUnverified`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CAL-01 | Fortnightly from Friday 4 December 2026 | 4 to 17 December, then 18 to 31 December |
| CAL-02 | Monthly from the 31st, January 2027 | 31 January to 27 February, then 28 February to 30 March |
| CAL-03 | Pay day 25 December, a holiday, paid before | 24 December |
| CAL-04 | Hand-typed periods 1 to 14 and 14 to 28 | `PeriodsOverlap` |
