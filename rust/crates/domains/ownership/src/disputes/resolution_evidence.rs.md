<!-- Keep disputed provisional proposal distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns keep disputed provisional proposal distinct for DisputeRef, candidate transfer and adjudication evidence.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Revocation blocks new action while dispute remains

# Integration

~~~text
Scoped DisputeRef, candidate transfer and adjudication evidence
   ↓
Keep disputed provisional proposal distinct
   ↓
Authorized resolution evidence review
~~~

# Scalability

Page indexed resolution evidence by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous resolution evidence and historical proof.

# Serialization

Versioned scope, DisputeRef, candidate transfer and adjudication evidence, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Eight-unit offline transfer stays draft.
