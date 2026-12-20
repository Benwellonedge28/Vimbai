<!-- Distinguish planned and observed deduction; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish planned and observed deduction for ReserveActionRef, exact cash proof and ledger evidence refs.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No recognized cash from arithmetic residual

# Integration

~~~text
Scoped ReserveActionRef, exact cash proof and ledger evidence refs
   ↓
Distinguish planned and observed deduction
   ↓
Authorized reconciliation review
~~~

# Scalability

Page indexed reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous reconciliation and historical proof.

# Serialization

Versioned scope, ReserveActionRef, exact cash proof and ledger evidence refs, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 60 verified leaves40 where approved basis100.
