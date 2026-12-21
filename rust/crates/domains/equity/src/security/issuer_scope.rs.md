<!-- Check issuer permissions independent of share stake; planned design only, no implementation claimed. -->

# Ownership

This file owns check issuer permissions independent of share stake for IssuerId, holder scope and active capability.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Interest proposal never grants Book access

# Integration

~~~text
Scoped IssuerId, holder scope and active capability
   ↓
Check issuer permissions independent of share stake
   ↓
Authorized issuer scope review
~~~

# Scalability

Page indexed issuer scope by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous issuer scope and historical proof.

# Serialization

Versioned scope, IssuerId, holder scope and active capability, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Unapproved holder blocked with no register effect.
