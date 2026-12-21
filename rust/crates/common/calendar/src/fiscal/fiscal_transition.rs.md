<!-- Fiscal extra-week boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns applying an explicit fiscal transition policy to period boundaries.

# Does not own

This file does not own Accounting period close or interpreting law.

# Invariants

An extra week belongs to one explicitly designated period; prior policy editions remain replayable.

# Integration

~~~text
Fiscal policy and epoch
   ↓
Fiscal extra-week boundary
   ↓
Period lookup
~~~

# Scalability

Index period and fiscal year without year-count cap.

# Determinism

Pin epoch, pattern and extra-week rule.

# Resource safety

Reject inverted or overlapping windows.

# Errors

Uncovered and MissingPolicy differ from invalid bounds.

# Serialization

Persist policy edition and period endpoints.

# Testing

**Proposed; NotRun.** For 4-4-5 fixture week 53 belongs to final period once.
