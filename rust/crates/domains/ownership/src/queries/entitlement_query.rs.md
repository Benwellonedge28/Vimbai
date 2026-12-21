<!-- Read each qualified right separately; planned design only, no implementation claimed. -->

# Ownership

This file owns read each qualified right separately for RightScope, record-date edition and source proof.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

A conditional interest cannot imply votes or issuance

# Integration

~~~text
Scoped RightScope, record-date edition and source proof
   ↓
Read each qualified right separately
   ↓
Authorized entitlement query review
~~~

# Scalability

Page indexed entitlement query by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous entitlement query and historical proof.

# Serialization

Versioned scope, RightScope, record-date edition and source proof, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Reserved consent survives distinct ordinary vote rule.
