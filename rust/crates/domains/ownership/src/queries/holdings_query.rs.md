<!-- Read holdings and paid basis as separate fields; planned design only, no implementation claimed. -->

# Ownership

This file owns read holdings and paid basis as separate fields for RegisterCut, subscription and receipt evidence status.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Registered unit count not confirmed cash

# Integration

~~~text
Scoped RegisterCut, subscription and receipt evidence status
   ↓
Read holdings and paid basis as separate fields
   ↓
Authorized holdings query review
~~~

# Scalability

Page indexed holdings query by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous holdings query and historical proof.

# Serialization

Versioned scope, RegisterCut, subscription and receipt evidence status, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 10×2 priced with12 verified leaves8.
