<!-- Store exact offering identity and versioned terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Store exact offering identity and versioned terms.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Rename does not mint successor identity

# Integration

~~~text
Approved publication evidence
   ↓
Store exact offering identity and versioned terms
   ↓
Offer discovery
~~~

# Scalability

Index or page the scoped offering_definition evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing offering_definition

# Resource safety

Enforce permission before reading and limit offering_definition data to configured bounds; no unsafe Rust

# Errors

Missing or revoked offering_definition evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for offering_definition

# Testing

**Proposed; NotRun.** Historical quote remains linked after rename
