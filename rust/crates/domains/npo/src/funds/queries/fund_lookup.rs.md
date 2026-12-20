<!-- Look up fund through exact programme scope; planned design only, no implementation claimed. -->

# Ownership

This file owns look up fund through exact programme scope for FundId, ProgrammeRef and viewer qualification.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Request cannot borrow another programme restrictions

# Integration

~~~text
Scoped FundId, ProgrammeRef and viewer qualification
   ↓
Look up fund through exact programme scope
   ↓
Authorized fund lookup review
~~~

# Scalability

Page indexed fund lookup by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous fund lookup and historical proof.

# Serialization

Versioned scope, FundId, ProgrammeRef and viewer qualification, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** B cannot read qualifying availability for A.
