<!-- Retain original party edges; planned design only, no implementation claimed. -->

# Ownership

This file owns retain original party edges for PartyLinkId and original policy revision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Totals never replace relationship identity

# Integration

~~~text
Scoped PartyLinkId and original policy revision
   ↓
Retain original party edges
   ↓
Authorized party relationship review
~~~

# Scalability

Page indexed party relationship records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior party relationship status and immutable history.

# Serialization

Versioned scope, PartyLinkId and original policy revision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Swapped beneficiary links block activation.
