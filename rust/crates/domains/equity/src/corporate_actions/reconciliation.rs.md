<!-- Match corporate action register evidence exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns match corporate action register evidence exactly for ActionCut and affected holder map.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Equal consolidated totals insufficient

# Integration

~~~text
Scoped ActionCut and affected holder map
   ↓
Match corporate action register evidence exactly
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

Versioned scope, ActionCut and affected holder map, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Changed holders trigger unresolved outcome.
