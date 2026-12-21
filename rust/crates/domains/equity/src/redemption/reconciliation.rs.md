<!-- Match exact qualified settlement references; planned design only, no implementation claimed. -->

# Ownership

This file owns match exact qualified settlement references for RedemptionCut, original receipt and expected stated amount.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Payment labels are not bank or Ledger evidence

# Integration

~~~text
Scoped RedemptionCut, original receipt and expected stated amount
   ↓
Match exact qualified settlement references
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

Versioned scope, RedemptionCut, original receipt and expected stated amount, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Confirmed60 and payable100 shown independently.
