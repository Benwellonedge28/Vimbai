<!-- Source qualified right types independently; planned design only, no implementation claimed. -->

# Ownership

This file owns source qualified right types independently for VoteEntitlementRef and actual record-date position.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No ordinary vote from economic interest alone

# Integration

~~~text
Scoped VoteEntitlementRef and actual record-date position
   ↓
Source qualified right types independently
   ↓
Authorized voting entitlement review
~~~

# Scalability

Page indexed voting entitlement by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous voting entitlement and historical proof.

# Serialization

Versioned scope, VoteEntitlementRef and actual record-date position, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Reserved consent remains separately visible.
