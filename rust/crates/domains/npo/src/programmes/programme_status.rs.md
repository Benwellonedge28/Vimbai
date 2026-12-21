<!-- Separate planned active and qualified outcome status; planned design only, no implementation claimed. -->

# Ownership

This file owns separate planned active and qualified outcome status for StatusCut, participation and delivery facts.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Activity status not evidence of persons served

# Integration

~~~text
Scoped StatusCut, participation and delivery facts
   ↓
Separate planned active and qualified outcome status
   ↓
Authorized programme status review
~~~

# Scalability

Page indexed programme status by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous programme status and historical proof.

# Serialization

Versioned scope, StatusCut, participation and delivery facts, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Keep 100/70/50 separate.
