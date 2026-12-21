<!-- Check scope of accepted title evidence independently; planned design only, no implementation claimed. -->

# Ownership

This file owns check scope of accepted title evidence independently for OwnershipFactRef and exact qualified issuer scope.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Wrong issuer approval or user role not transfer evidence

# Integration

~~~text
Scoped OwnershipFactRef and exact qualified issuer scope
   ↓
Check scope of accepted title evidence independently
   ↓
Authorized ownership evidence review
~~~

# Scalability

Page indexed ownership evidence by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous ownership evidence and historical proof.

# Serialization

Versioned scope, OwnershipFactRef and exact qualified issuer scope, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Same label positions remain separate.
