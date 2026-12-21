<!-- Issue read proof only for covered complete cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped reconciliation evidence.

# Does not own

This file does not own Payment or VAT certification.

# Invariants

Include completeness and unresolved disputes; do not claim covered range after cancellation.

# Integration

~~~text
Qualified cohort
   ↓
Issue read proof only for covered complete cut
   ↓
Authorized audit view
~~~

# Scalability

Page covered cohort.

# Determinism

Pin original snapshots.

# Resource safety

No certificate from partial view.

# Errors

CoverageIncomplete.

# Serialization

Cut and source digests.

# Testing

**Proposed; NotRun.** 501 scoped rows required, partial cannot qualify.
