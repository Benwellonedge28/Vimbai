<!-- Retain sponsor successor mapping exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns retain sponsor successor mapping exactly for PriorSponsor, new proposed ID and source revision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Old mapping remains readable; no automatic member assignment

# Integration

~~~text
Scoped PriorSponsor, new proposed ID and source revision
   ↓
Retain sponsor successor mapping exactly
   ↓
Authorized successor sponsor review
~~~

# Scalability

Page indexed successor sponsor records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior successor sponsor status and immutable history.

# Serialization

Versioned scope, PriorSponsor, new proposed ID and source revision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Swapped balances fail candidate.
