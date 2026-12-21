<!-- Record performer and reviewer as separate parts; planned design only, no implementation claimed. -->

# Ownership

This file owns record performer and reviewer as separate parts for ActorAssignments and review edition.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Task allocation cannot satisfy independence alone

# Integration

~~~text
Scoped ActorAssignments and review edition
   ↓
Record performer and reviewer as separate parts
   ↓
Authorized responsibility assignment review
~~~

# Scalability

Page indexed responsibility assignment records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior responsibility assignment status and immutable history.

# Serialization

Versioned scope, ActorAssignments and review edition, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Same actor denied regardless approved assignment.
