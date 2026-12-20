<!-- Certification claim scope; planned design only, no implementation claimed. -->

# Ownership

This file owns checking that a certificate reference covers exact lot, origin assertion and edition.

# Does not own

This file does not own approving government certification or replacing independent proof.

# Invariants

A certificate for one lot/country cannot be attached to another origin claim merely because supplier names match.

# Integration

~~~text
Scoped origin claim and independently evaluated certificate ref
   ↓
Certification claim scope
   ↓
Qualification check
~~~

# Scalability

Resolve only exact scoped artifacts with bounded metadata read.

# Determinism

Freeze issuer decision and valid interval.

# Resource safety

Do not distribute certificate content automatically.

# Errors

MissingIndependentProof, WrongLot and ExpiredEvidence differ.

# Serialization

Store lot, issuer/validity ref and qualified assertion.

# Testing

**Proposed; NotRun.** Without exact independent proof, supplier country-of-origin remains claimed.
