<!-- Read separate declared posted and settled statuses; planned design only, no implementation claimed. -->

# Ownership

This file owns read separate declared posted and settled statuses for AppropriationCut, verified owner receipts and outcome statuses.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Appropriation report not accounting confirmation

# Integration

~~~text
Scoped AppropriationCut, verified owner receipts and outcome statuses
   ↓
Read separate declared posted and settled statuses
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

Versioned scope, AppropriationCut, verified owner receipts and outcome statuses, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Approved declaration with missing Ledger proof stays unposted.
