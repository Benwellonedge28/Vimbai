<!-- Keep proposed public programme appeal and verified impact separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep proposed public programme appeal and verified impact separate for AppealRef, observation data and release grant.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Appeal approval no donor delivery or impact proof

# Integration

~~~text
Scoped AppealRef, observation data and release grant
   ↓
Keep proposed public programme appeal and verified impact separate
   ↓
Authorized programme appeal review
~~~

# Scalability

Page indexed programme appeal by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous programme appeal and historical proof.

# Serialization

Versioned scope, AppealRef, observation data and release grant, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Zero observed rows remains unavailable not zero impact.
