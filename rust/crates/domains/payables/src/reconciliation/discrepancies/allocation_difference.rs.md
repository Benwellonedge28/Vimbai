<!-- Show exact unpaid discrepancy by evidence class; planned design only, no implementation claimed. -->

# Ownership

This file owns Due100 until qualified application, then70.

# Does not own

This file does not own External funds movement, payments execution, delivery or authoritative journal mutation.

# Invariants

No synthetic close.

# Integration

~~~text
USD100 due and independently observed30
   ↓
Show exact unpaid discrepancy by evidence class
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

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid.
