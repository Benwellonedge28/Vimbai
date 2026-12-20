<!-- Preserve separate treasury holder positions; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve separate treasury holder positions for TreasuryClass, holders and register scope.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Identity mappings cannot be replaced by same counts

# Integration

~~~text
Scoped TreasuryClass, holders and register scope
   ↓
Preserve separate treasury holder positions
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

Versioned scope, TreasuryClass, holders and register scope, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Equal totals and shifted holder mappings block cutover.
