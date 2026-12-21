<!-- Qualify paid subscription from exact applied result; planned design only, no implementation claimed. -->

# Ownership

This file owns USD8 unpaid plus separate posting evidence.

# Does not own

This file does not own Payment execution, title mutation, Book grants or financial posting.

# Invariants

Same amount for another Book/issuer does not qualify.

# Integration

~~~text
USD20 subscription and verified USD12 application
   ↓
Qualify paid subscription from exact applied result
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

**Proposed; NotRun.** **Register and financial independence (NotRun).** Ten registered shares at USD2 subscription price imply USD20 subscribed basis, not paid. Confirm USD12 received and applied to stated scope. Keep USD8 unpaid and qualify Ledger effect only when matching owned durable receipt is present. An equal USD12 receipt for another issuer or Book does not qualify, and ownership does not initiate payout.
