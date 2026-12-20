<!-- Preserve legal lender and authority separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized read-only lender ref.

# Does not own

This file does not own Carrying out financial activity, external communications, or altering authority or evidence.

# Invariants

No contact or same-name reuse.

# Integration

~~~text
Original lender identity plus qualified relation
   ↓
Preserve legal lender and authority separately
   ↓
Authorized advisory and original record evidence consumers
~~~

# Scalability

Page only scoped original sources and fixed-cut model inputs.

# Determinism

Pin original Book, Money roles, source revision and policy basis.

# Resource safety

Unknowns remain explicit; no movement or irreversible effect from evidence reads.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry typed source references and distinct observed and hypothetical statuses.

# Testing

**Proposed; NotRun.** An approved reference for Book A cannot be reused for Book B even with equal display institution. A lender reference is not an approval or funding receipt.
