<!-- Separate approved request and observed cash and ledger; planned design only, no implementation claimed. -->

# Ownership

This file owns separate approved request and observed cash and ledger for CandidateRequestRef, scoped receipt and owner status.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No funds action on reconciliation review

# Integration

~~~text
Scoped CandidateRequestRef, scoped receipt and owner status
   ↓
Separate approved request and observed cash and ledger
   ↓
Authorized drawdown reconciliation review
~~~

# Scalability

Page indexed drawdown reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous drawdown reconciliation and historical proof.

# Serialization

Versioned scope, CandidateRequestRef, scoped receipt and owner status, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 30 verified observed not yet recognized and posted.
