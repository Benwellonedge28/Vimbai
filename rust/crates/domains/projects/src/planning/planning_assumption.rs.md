<!-- Scoped planning assumptions; planned design only, no implementation claimed. -->

# Ownership

This file owns retain cost basis and source dependency references.

# Does not own

This file does not own approving spend or reconciling financial amounts.

# Invariants

Cost assumption revision cannot be mixed with incompatible work scope under same approval.

# Integration

~~~text
Assumption evidence and work scope edition
   ↓
Scoped planning assumptions
   ↓
Plan compatibility check
~~~

# Scalability

Page assumption set by scenario and scope.

# Determinism

Pin each assumption provenance and cutoff.

# Resource safety

No extrapolation of uncovered assumptions.

# Errors

AssumptionBasisIncompatible.

# Serialization

Keep role, original input and exact edition.

# Testing

**Proposed; NotRun.** Different revisions retain previous qualified plan.
