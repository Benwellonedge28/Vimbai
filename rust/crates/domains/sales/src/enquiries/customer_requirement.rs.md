<!-- Retain named request criteria as evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain named request criteria as evidence.

# Does not own

This file does not own Producer authority, unsanctioned communication, payment, stock movement or Ledger effects.

# Invariants

Customer requests don't grant authority to operator

# Integration

~~~text
Buyer scoped requirements
   ↓
Retain named request criteria as evidence
   ↓
Enquiry conversion proposal
~~~

# Scalability

Index or page the scoped customer_requirement evidence at a pinned cut

# Determinism

Bind the owner proof to exact source editions and original identity before changing customer_requirement

# Resource safety

Enforce permission before reading and limit customer_requirement data to configured bounds; no unsafe Rust

# Errors

Missing or revoked customer_requirement evidence remains visibly unresolved without fallback

# Serialization

Typed scope, edition, source reference and explicit uncertainty for customer_requirement

# Testing

**Proposed; NotRun.** Stale approval still blocks conversion to protected action
