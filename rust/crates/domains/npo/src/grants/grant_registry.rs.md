<!-- Verify exact link from grant to conditions; planned design only, no implementation claimed. -->

# Ownership

This file owns verify exact link from grant to conditions for GrantRef, original RestrictionId and mapping receipt.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Equal row counts don't establish identity

# Integration

~~~text
Scoped GrantRef, original RestrictionId and mapping receipt
   ↓
Verify exact link from grant to conditions
   ↓
Authorized grant registry review
~~~

# Scalability

Page indexed grant registry by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous grant registry and historical proof.

# Serialization

Versioned scope, GrantRef, original RestrictionId and mapping receipt, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Changed restriction blocks migration.
