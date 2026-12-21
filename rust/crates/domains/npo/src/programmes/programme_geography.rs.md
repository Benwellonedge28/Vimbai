<!-- Use scoped aggregates without revealing participant locations; planned design only, no implementation claimed. -->

# Ownership

This file owns use scoped aggregates without revealing participant locations for RegionScope, ProgrammeCut and current export grant.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

No named delivery or location disclosure to revoked reader

# Integration

~~~text
Scoped RegionScope, ProgrammeCut and current export grant
   ↓
Use scoped aggregates without revealing participant locations
   ↓
Authorized programme geography review
~~~

# Scalability

Page indexed programme geography by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous programme geography and historical proof.

# Serialization

Versioned scope, RegionScope, ProgrammeCut and current export grant, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** Prior aggregate retained after revoke.
