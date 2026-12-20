<!-- Keep award and exercise separate from issued units; planned design only, no implementation claimed. -->

# Ownership

This file owns keep award and exercise separate from issued units for GrantStage, verified issuance evidence and owner scope.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No outstanding units changed from vest or exercise only

# Integration

~~~text
Scoped GrantStage, verified issuance evidence and owner scope
   ↓
Keep award and exercise separate from issued units
   ↓
Authorized issuance reconciliation review
~~~

# Scalability

Page indexed issuance reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous issuance reconciliation and historical proof.

# Serialization

Versioned scope, GrantStage, verified issuance evidence and owner scope, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Only original confirmed issuance alters outstanding.
