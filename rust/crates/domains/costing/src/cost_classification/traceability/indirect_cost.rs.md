<!-- Indirect traceability axis; planned design only, no implementation claimed. -->

# Ownership

This file owns test whether a cost is attributable directly to a scoped object.

# Does not own

This file does not own changing fixed or variable status.

# Invariants

No direct claim without documented mapping; absence of evidence is unknown rather than inferred direct

# Integration

~~~text
Object and source evidence
   ↓
Indirect traceability axis
   ↓
Cost allocation eligibility
~~~

# Scalability

index source links by scoped object

# Determinism

bind source and object revisions

# Resource safety

do not search foreign Book by label

# Errors

TraceabilityUnknown, WrongScope

# Serialization

traceability value and source refs separately

# Testing

**Proposed; NotRun.** Factory lease retains fixed behaviour when classified indirect.
