<!-- Preserve original issuer/version; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped original attachment linked to intake.

# Does not own

This file does not own External funds movement, payments execution, delivery or authoritative journal mutation.

# Invariants

Same number different qualified supplier distinct.

# Integration

~~~text
Qualified supplier and source invoice IDs
   ↓
Preserve original issuer/version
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
