<!-- Keep joint owners identified in exact scope; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned joint position.

# Does not own

This file does not own Payment execution, title mutation, Book grants or financial posting.

# Invariants

Shared names or platform roles cannot resolve title.

# Integration

~~~text
Qualified holder set and stable class IDs
   ↓
Keep joint owners identified in exact scope
   ↓
Authorized scope and register review
~~~

# Scalability

Page scoped holders, classes or facts at a common source cut.

# Determinism

Pin quantity basis, scope and effective/evidence edition.

# Resource safety

No implicit effects or disclosure from admission of a projection.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **Identity and ownership scope (NotRun).** Two unrelated issuers use the same class label and two holders use the same name. Register 100 units in each exact issuer/class with stable IDs. An approval from the other issuer or a Book user role cannot commit a transfer. A same-owner profile change preserves historical IDs and grants no access; test across Personal, Household, Community, Hustle, Sole Trader and Company.
