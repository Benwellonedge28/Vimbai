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
