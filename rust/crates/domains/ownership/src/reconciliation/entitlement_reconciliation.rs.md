<!-- Compare independent rights types and recorded proof; planned design only, no implementation claimed. -->

# Ownership

This file owns compare independent rights types and recorded proof for EntitlementCut, rule version and source grants.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Do not infer one right from another

# Integration

~~~text
Scoped EntitlementCut, rule version and source grants
   ↓
Compare independent rights types and recorded proof
   ↓
Authorized entitlement reconciliation review
~~~

# Scalability

Page indexed entitlement reconciliation by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous entitlement reconciliation and historical proof.

# Serialization

Versioned scope, EntitlementCut, rule version and source grants, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Confirmed reserved consent not denied because no ordinary vote.
