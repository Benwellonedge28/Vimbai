<!-- Keep voting terms and qualified holders separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep voting terms and qualified holders separate for VoteTermsRev and holder proof.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

A draft certificate provides no verified voting or access

# Integration

~~~text
Scoped VoteTermsRev and holder proof
   ↓
Keep voting terms and qualified holders separate
   ↓
Authorized voting review
~~~

# Scalability

Page indexed voting by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous voting and historical proof.

# Serialization

Versioned scope, VoteTermsRev and holder proof, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Unconfirmed holder proposal does not qualify voting.
