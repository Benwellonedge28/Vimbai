<!-- Conflicting observation case; planned design only, no implementation claimed. -->

# Ownership

This file owns dispute records for incomparable or conflicting bound observations.

# Does not own

This file does not own operating sensors or creating a payable.

# Invariants

Retain both readings and threshold edition. Arrival order cannot establish the qualifying reading.

# Integration

~~~text
Independent qualified observations
   ↓
Conflicting observation case
   ↓
Assessment reviewer
~~~

# Scalability

Page scoped evidence history.

# Determinism

Pin observations and threshold windows.

# Resource safety

Store authorized references rather than raw readings in summaries.

# Errors

MissingEvidence, IncompatibleWindow and UnresolvedConflict differ.

# Serialization

Record two refs, comparable windows and resolution owner.

# Testing

**Proposed; NotRun.** Readings straddling threshold remain disputed without a payable.
