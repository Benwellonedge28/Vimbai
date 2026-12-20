<!-- Reconcile observed buyback evidence without executing it; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile observed buyback evidence without executing it for ActionScope, expected amount and independent cash proof.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Legacy paid status not settlement confirmation

# Integration

~~~text
Scoped ActionScope, expected amount and independent cash proof
   ↓
Reconcile observed buyback evidence without executing it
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

Versioned scope, ActionScope, expected amount and independent cash proof, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 100 legacy paid versus 60 proof leaves40.
