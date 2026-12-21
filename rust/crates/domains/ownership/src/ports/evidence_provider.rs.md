<!-- Read owner-certified subscription or receipt independently; planned design only, no implementation claimed. -->

# Ownership

This file owns read owner-certified subscription or receipt independently for RequestedEvidenceKind, scoped issuer and authority proof.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Provider read cannot send payout or confirm Ledger by amount

# Integration

~~~text
Scoped RequestedEvidenceKind, scoped issuer and authority proof
   ↓
Read owner-certified subscription or receipt independently
   ↓
Authorized evidence provider review
~~~

# Scalability

Page indexed evidence provider by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous evidence provider and historical proof.

# Serialization

Versioned scope, RequestedEvidenceKind, scoped issuer and authority proof, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** USD12 different issuer fails eligible coverage.
