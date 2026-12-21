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
