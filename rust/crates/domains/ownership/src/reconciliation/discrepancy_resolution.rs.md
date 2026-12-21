<!-- Scope mapping discrepancy review only; planned design only, no implementation claimed. -->

# Ownership

This file owns scope mapping discrepancy review only for MismatchId, affected source keys and original snapshot.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Resolving review does not enact transfer or publish replacement

# Integration

~~~text
Scoped MismatchId, affected source keys and original snapshot
   ↓
Scope mapping discrepancy review only
   ↓
Authorized discrepancy resolution review
~~~

# Scalability

Page indexed discrepancy resolution by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous discrepancy resolution and historical proof.

# Serialization

Versioned scope, MismatchId, affected source keys and original snapshot, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Equal totals and wrong issuer require explicit intervention.
