<!-- Offer acceptance is not commencement; planned design only, no implementation claimed. -->

# Ownership

This file owns candidate acceptance of exact effective offer.

# Does not own

This file does not own starting employment, granting access or creating Payroll facts.

# Invariants

Bind scoped candidate and original offer edition. An accepted future start advances recruiting only; independent employment commencement applies at relevant cut. Old or expired edition cannot activate successor employment.

# Integration

~~~text
Approved offer and assent
   ↓
Offer acceptance is not commencement
   ↓
Appointment review
~~~

# Scalability

Page offer history with stable candidate IDs.

# Determinism

Pin revision, interval and original response.

# Resource safety

Only scoped candidate evidence; no permission side effect.

# Errors

OfferChanged, AcceptanceExpired, CommencementUnconfirmed.

# Serialization

Offer/candidate identity, acceptance and separate commencement status.

# Testing

**Proposed; NotRun.** Accept July 15 offer July 1: no active job, pay or access. Changed terms require new assent.
