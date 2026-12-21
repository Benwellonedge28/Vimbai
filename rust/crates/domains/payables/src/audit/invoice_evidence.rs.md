<!-- Distinguish invoice intake and admitted liability; planned design only, no implementation claimed. -->

# Ownership

This file owns Verified bill evidence/proposed distinction.

# Does not own

This file does not own External funds movement, payments execution, delivery or authoritative journal mutation.

# Invariants

Duplicate import must not duplicate USD100 open item.

# Integration

~~~text
Scoped supplier original source and owner receipt
   ↓
Distinguish invoice intake and admitted liability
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

**Proposed; NotRun.** A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct.
