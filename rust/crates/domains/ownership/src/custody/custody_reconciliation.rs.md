<!-- Preserve identifiable amounts and remainder; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve identifiable amounts and remainder for PoolCut, CustodianRef and assignments.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Do not distribute unexplained residual

# Integration

~~~text
Scoped PoolCut, CustodianRef and assignments
   ↓
Preserve identifiable amounts and remainder
   ↓
Authorized custody reconciliation review
~~~

# Scalability

Page indexed custody reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous custody reconciliation and historical proof.

# Serialization

Versioned scope, PoolCut, CustodianRef and assignments, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 60 with25+20 assigned leaves15 unresolved.
