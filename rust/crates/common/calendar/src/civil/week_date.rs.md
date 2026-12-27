# civil/week_date.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Weeks as ISO 8601 numbers them, written `2026-W53-5`.

| Rule | Where it is tested |
| --- | --- |
| Weeks near New Year belong to the year of their Thursday | `weeks_near_new_year_belong_to_the_year_of_their_thursday` |
| Every day goes to its week and back, and a week that does not exist is refused | `every_day_goes_to_its_week_and_back` |

<!-- Civil week-date boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns mapping a representable date into a specified week-year convention.

# Does not own

This file does not own locale preferences or fiscal period rules.

# Invariants

Week-year can differ from Gregorian year; explicit week convention is required and cannot be inferred from display locale.

# Integration

~~~text
Qualified civil date and week convention
   ↓
Civil week-date boundary
   ↓
Week-date conversion
~~~

# Scalability

Stream date requests under bounded effort.

# Determinism

Pin convention, calendar edition and civil year.

# Resource safety

Use checked integer operations and reject unsupported dates.

# Errors

UnrepresentableDate and MissingWeekConvention differ.

# Serialization

Store week-year, week, weekday and governing basis.

# Testing

**Proposed; NotRun.** A week crossing New Year retains the same declared week-year scheme across date range.
