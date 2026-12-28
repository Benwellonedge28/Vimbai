# arithmetic/weeks.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Days are added and counted by `CivilDate` in `vimbai_common::temporal`, which refuses a day outside the years 1 to 9999. A week is seven days.

<!-- Checked civil week arithmetic; planned design only, no implementation claimed. -->

# Ownership

This file owns adding an exact integral count of civil weeks to a date.

# Does not own

This file does not own instant arithmetic or choosing a business-day adjustment.

# Invariants

Seven civil days resolve from Calendar basis, not seven fixed-length UTC periods. Date overflow is typed.

# Integration

~~~text
Civil date and signed week step
   ↓
Checked civil week arithmetic
   ↓
Schedule planning
~~~

# Scalability

Evaluate independently without a fixed number of requests.

# Determinism

Freeze Gregorian basis and checked stepping.

# Resource safety

Reject stepping beyond representable date range.

# Errors

Overflow and InvalidDate differ.

# Serialization

Record original date, exact step and result kind.

# Testing

**Proposed; NotRun.** Stepping outside representable date range reports Overflow rather than wrapping.
