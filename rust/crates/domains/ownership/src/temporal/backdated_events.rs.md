<!-- Preserve former cuts on restatements; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve former cuts on restatements for BackdatedCandidateRef, prior cut and successor scope.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Old report remains unchanged

# Integration

~~~text
Scoped BackdatedCandidateRef, prior cut and successor scope
   ↓
Preserve former cuts on restatements
   ↓
Authorized backdated events review
~~~

# Scalability

Page indexed backdated events by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous backdated events and historical proof.

# Serialization

Versioned scope, BackdatedCandidateRef, prior cut and successor scope, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Backdated event creates distinct revised view.
