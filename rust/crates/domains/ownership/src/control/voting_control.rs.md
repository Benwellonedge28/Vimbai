<!-- Compute candidate on qualified voting proof; planned design only, no implementation claimed. -->

# Ownership

This file owns compute candidate on qualified voting proof for VoteTermsEdition and exact path cut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No silent cycle suppression

# Integration

~~~text
Scoped VoteTermsEdition and exact path cut
   ↓
Compute candidate on qualified voting proof
   ↓
Authorized voting control review
~~~

# Scalability

Page indexed voting control by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous voting control and historical proof.

# Serialization

Versioned scope, VoteTermsEdition and exact path cut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Incomplete circular path keeps outcome unresolved.
