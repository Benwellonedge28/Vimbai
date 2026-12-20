<!-- Offer lifecycle not active appointment; planned design only, no implementation claimed. -->

# Ownership

This file owns record exact approved offer edition and status.

# Does not own

This file does not own creating employment or payroll.

# Invariants

Accepted before start remains nonoperative for payroll/account access.

# Integration

~~~text
Scoped offer, candidate receipt and planned start
   ↓
Offer lifecycle not active appointment
   ↓
Application view
~~~

# Scalability

Page offers by authorized recruitment scope.

# Determinism

Pin exact offer revision and acceptance identity.

# Resource safety

No historical offer substitution.

# Errors

OfferScopeMismatch.

# Serialization

Store acceptance and effective-start state separately.

# Testing

**Proposed; NotRun.** Accept pre-start then verify no active job/access.
