<!-- Link evidence without implying reimbursement; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent expense evidence reference.

# Does not own

This file does not own External funds movement, payments execution, delivery or authoritative journal mutation.

# Invariants

Advance or receipt cannot claim reimbursed difference.

# Integration

~~~text
Qualified receipt and pending employee claim
   ↓
Link evidence without implying reimbursement
   ↓
Authorized accounting evidence and administrative consumers
~~~

# Scalability

Page protected scope under fixed revisions and tracked source coverage.

# Determinism

Pin original identity, native Money and effective/recorded editions.

# Resource safety

No mutation or disclosure from incomplete proof.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact underlying reference and separate evidence roles.

# Testing

**Proposed; NotRun.** A USD 50 claim with a USD 20 advance is pending; do not treat USD 30 as paid. Only verified advance application and independent reimbursement evidence qualify the balance.
