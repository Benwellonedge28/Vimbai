<!-- Validate page exhaustiveness independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Coverage classification.

# Does not own

This file does not own Filling missing amounts.

# Invariants

Require monotonic covered cursor and no duplicate identities.

# Integration

~~~text
Paged eligible items
   ↓
Validate page exhaustiveness independently
   ↓
Ageing report
~~~

# Scalability

Bound page sizes.

# Determinism

Pin exact cursor snapshot.

# Resource safety

Never report zero for absent page.

# Errors

CoverageGap.

# Serialization

Known counts and proof slots.

# Testing

**Proposed; NotRun.** 501 requested and final page absent => incomplete.
