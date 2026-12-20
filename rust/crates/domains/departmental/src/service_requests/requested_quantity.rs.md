<!-- Immutable requested quantity basis; planned design only, no implementation claimed. -->

# Ownership

This file owns maintain request revision quantity for comparison.

# Does not own

This file does not own booking capacity directly.

# Invariants

Q rev3 requested 10; delivery seven doesn't shrink requested basis or synthesize three cancelled.

# Integration

~~~text
Approved request version and exact quantity
   ↓
Immutable requested quantity basis
   ↓
Delivery backlog view
~~~

# Scalability

Page exact request lines.

# Determinism

Pin revision and unit basis.

# Resource safety

No inferred lower demand from delivery status.

# Errors

UnknownRequestBasis.

# Serialization

Store requested unit and revision independently.

# Testing

**Proposed; NotRun.** After delivery seven, original requested ten still visible.
