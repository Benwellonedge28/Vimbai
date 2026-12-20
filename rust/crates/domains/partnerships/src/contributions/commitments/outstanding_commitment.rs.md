<!-- Outstanding partner capital commitment; planned design only, no implementation claimed. -->

# Ownership

This file owns calculating remaining qualified pledge against received contributions.

# Does not own

This file does not own recognizing interest, booking loans as capital or initiating charges.

# Invariants

Qualified partner loan amounts cannot satisfy a capital commitment. Outstanding is based only on attributable contribution receipts.

# Integration

~~~text
Scoped commitment and recognized contribution evidence
   ↓
Outstanding partner capital commitment
   ↓
Capital oversight
~~~

# Scalability

Page eligible applications and retain exact decimal totals.

# Determinism

Pin agreement revision, category and original receipt ids.

# Resource safety

Don't combine mismatched currency or relationship references.

# Errors

MissingReceipt, WrongPurpose and CurrencyMismatch differ.

# Serialization

Serialize commitment, applied capital and exact outstanding, with loan refs separate.

# Testing

**Proposed; NotRun.** USD100 commitment with USD60 capital received leaves USD40 outstanding, independently of USD20 loan.
