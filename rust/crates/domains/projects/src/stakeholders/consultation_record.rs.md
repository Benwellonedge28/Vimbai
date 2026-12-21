<!-- Consultation attendance versus decision; planned design only, no implementation claimed. -->

# Ownership

This file owns record scoped attendance and proposed mitigation evidence.

# Does not own

This file does not own approving decisions or risk reduction.

# Invariants

Attendance and mitigation proposal are not formal consultation decision or demonstrated risk reduction.

# Integration

~~~text
Qualified meeting attendance and proposal
   ↓
Consultation attendance versus decision
   ↓
Governance view
~~~

# Scalability

Page scoped records after visibility filtering.

# Determinism

Pin event cut and participant roles.

# Resource safety

Restricted identifiers absent from errors and totals.

# Errors

DecisionMissing, DisclosureDenied.

# Serialization

Keep attendance and optional decision refs independent.

# Testing

**Proposed; NotRun.** Proposed mitigation leaves risk result unqualified.
