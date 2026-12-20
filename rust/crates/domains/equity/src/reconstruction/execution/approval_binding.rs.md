<!-- Reconcile approval evidence for historic reconstruction only; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile approval evidence for historic reconstruction only for ReconstructionIntentDigest and scoped approval refs.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Approval is no repository, register, or financial action

# Integration

~~~text
Scoped ReconstructionIntentDigest and scoped approval refs
   ↓
Reconcile approval evidence for historic reconstruction only
   ↓
Authorized approval binding review
~~~

# Scalability

Page indexed approval binding by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous approval binding and historical proof.

# Serialization

Versioned scope, ReconstructionIntentDigest and scoped approval refs, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Wrong holder map remains blocked despite approval.
