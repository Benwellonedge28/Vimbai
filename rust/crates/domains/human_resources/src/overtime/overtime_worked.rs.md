<!-- Observed worked time not scheduled time; planned design only, no implementation claimed. -->

# Ownership

This file owns record exact approved work evidence separately from its schedule.

# Does not own

This file does not own classifying overtime pay or issuing remuneration.

# Invariants

Worker scheduled 8 but seven approved means seven eligible time hours; never extend to eight by schedule.

# Integration

~~~text
Observed time and explicit approval
   ↓
Observed worked time not scheduled time
   ↓
Time evidence handoff
~~~

# Scalability

Page disjoint intervals.

# Determinism

Pin work dates and original approval once.

# Resource safety

Avoid auto pay classifications.

# Errors

WorkedTimeUnverified.

# Serialization

Retain scheduled, observed and approved role quantities.

# Testing

**Proposed; NotRun.** Assert 7 eligible and no extra hour from scheduled 8.
