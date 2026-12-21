<!-- Preserve donor identities within authorized scope; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve donor identities within authorized scope for DonorId, viewer permissions and programme cut.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Name data not available from aggregate report access

# Integration

~~~text
Scoped DonorId, viewer permissions and programme cut
   ↓
Preserve donor identities within authorized scope
   ↓
Authorized donor registry review
~~~

# Scalability

Page indexed donor registry by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous donor registry and historical proof.

# Serialization

Versioned scope, DonorId, viewer permissions and programme cut, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Revoked reader receives no named output.
