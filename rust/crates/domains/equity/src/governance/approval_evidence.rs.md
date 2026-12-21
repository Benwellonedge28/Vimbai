<!-- Read durable governance decision separately from finance; planned design only, no implementation claimed. -->

# Ownership

This file owns read durable governance decision separately from finance for ApprovalRef and FinanceOutcomeState.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No implied payment or Ledger effect

# Integration

~~~text
Scoped ApprovalRef and FinanceOutcomeState
   ↓
Read durable governance decision separately from finance
   ↓
Authorized approval evidence review
~~~

# Scalability

Page indexed approval evidence by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous approval evidence and historical proof.

# Serialization

Versioned scope, ApprovalRef and FinanceOutcomeState, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Approved declaration unresolved posting.
