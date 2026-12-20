<!-- Separate expected utilisation and actual commitments; planned design only, no implementation claimed. -->

# Ownership

This file owns separate expected utilisation and actual commitments for Scope, funds cut and allocation proof.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No mixing different purposes or uncertified resources

# Integration

~~~text
Scoped Scope, funds cut and allocation proof
   ↓
Separate expected utilisation and actual commitments
   ↓
Authorized fund utilisation review
~~~

# Scalability

Page indexed fund utilisation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous fund utilisation and historical proof.

# Serialization

Versioned scope, Scope, funds cut and allocation proof, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Programme B has none eligible.
