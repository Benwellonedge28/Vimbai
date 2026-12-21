<!-- Half-open civil week bounds; planned design only, no implementation claimed. -->

# Ownership

This file owns providing exact first day and excluded next boundary under approved convention.

# Does not own

This file does not own fiscal/calendar bank holiday policy.

# Invariants

A week belongs to explicit civil calendar edition. Use inclusive lower and excluded upper bound; boundary lookup may not add a day at the end.

# Integration

~~~text
Civil date and week convention
   ↓
Half-open civil week bounds
   ↓
Calendar range reader
~~~

# Scalability

Support bounded lookups without scanning a whole year.

# Determinism

Pin start-of-week rule and edition.

# Resource safety

Use checked boundary arithmetic.

# Errors

CalendarCoverageMissing and DateOverflow differ.

# Serialization

Store lower and upper dates with half-open tag.

# Testing

**Proposed; NotRun.** A date exactly at next week's start is not included in prior range.
