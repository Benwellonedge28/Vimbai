<!-- Verify approval at exact scoped operation; planned design only, no implementation claimed. -->

# Ownership

This file owns verify approval at exact scoped operation for ApprovalRef, AuthorityRevision and IntentDigest.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Revoked approval cannot resume new write

# Integration

~~~text
Scoped ApprovalRef, AuthorityRevision and IntentDigest
   ↓
Verify approval at exact scoped operation
   ↓
Authorized approval evidence review
~~~

# Scalability

Page indexed approval evidence by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous approval evidence and historical proof.

# Serialization

Versioned scope, ApprovalRef, AuthorityRevision and IntentDigest, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Changed units under original OpId conflict.
