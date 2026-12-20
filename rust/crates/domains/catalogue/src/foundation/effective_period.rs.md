<!-- Catalogue effective period; planned design only, no implementation claimed. -->

# Ownership

This file owns Catalogue facts at qualified effective time.

# Does not own

This file does not own Civil clock authority or accepted order amendments.

# Invariants

Resolve exact edition for time; never mutate previous accepted terms

# Integration

~~~text
Reference clock context and edition period
   ↓
Catalogue effective period
   ↓
Catalogue lookup
~~~

# Scalability

Index by stable key and interval

# Determinism

Use half-open intervals and captured time

# Resource safety

Reject overlapping eligible periods without configured resolution

# Errors

Ambiguous edition distinct from missing interval

# Serialization

Qualified start inclusive, end exclusive and edition

# Testing

**Proposed; NotRun.** Lookup immediately before and at R2 boundary while old quote remains USD10
