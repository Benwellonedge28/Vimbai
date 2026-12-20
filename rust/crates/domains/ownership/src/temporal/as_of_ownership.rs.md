<!-- Read stable issuer/class holdings at selected time; planned design only, no implementation claimed. -->

# Ownership

This file owns read stable issuer/class holdings at selected time for IssuerClassCut and holder identity refs.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Same labels do not merge positions

# Integration

~~~text
Scoped IssuerClassCut and holder identity refs
   ↓
Read stable issuer/class holdings at selected time
   ↓
Authorized as of ownership review
~~~

# Scalability

Page indexed as of ownership by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous as of ownership and historical proof.

# Serialization

Versioned scope, IssuerClassCut and holder identity refs, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Two issuers each retain100 distinct units.
