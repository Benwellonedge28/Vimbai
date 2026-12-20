<!-- Successor employment edition; planned design only, no implementation claimed. -->

# Ownership

This file owns admit only qualified change linked to predecessor.

# Does not own

This file does not own automatically advancing payroll period.

# Invariants

Offered extension isn't successor until independently accepted, previous end stays active.

# Integration

~~~text
Prior term and proposed successor acceptance
   ↓
Successor employment edition
   ↓
Employment state owner
~~~

# Scalability

Compare scoped successor versions.

# Determinism

Pin original approval/acceptance digest.

# Resource safety

No edits to older edition.

# Errors

AcceptanceMissing, StaleRevision.

# Serialization

Carry both terms and only qualified active pointer.

# Testing

**Proposed; NotRun.** Pending fixed-term change leaves old end date.
