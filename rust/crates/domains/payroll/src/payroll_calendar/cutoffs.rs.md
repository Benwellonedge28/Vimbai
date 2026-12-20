<!-- Explicit as-known payroll cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify which approved inputs were known before payroll close.

# Does not own

This file does not own altering lock or making financial action.

# Invariants

Late increase from 24 to 26 leaves old cut unchanged.

# Integration

~~~text
Approved cut and precise time evidence
   ↓
Explicit as-known payroll cutoff
   ↓
Payroll calculation metadata
~~~

# Scalability

Partition periods and accepted input scopes.

# Determinism

Track effective vs recorded times separately.

# Resource safety

Missing cutoff renders membership unknown.

# Errors

CutoffUnverified.

# Serialization

Persist frozen cut and approval versions.

# Testing

**Proposed; NotRun.** Close with 24 then admit separately +2 as potential later.
