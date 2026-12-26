<!-- Validate edition/applicability together; planned design only, no implementation claimed. -->

# Ownership

This file owns validate edition/applicability together for ValidatedConfig, effective cut and scope.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

A valid config still not authoritative without approved applicability

# Integration

~~~text
Scoped ValidatedConfig, effective cut and scope
   ↓
Validate edition/applicability together
   ↓
Authorized configuration validation review
~~~

# Scalability

Page indexed configuration validation records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior configuration validation status and immutable history.

# Serialization

Versioned scope, ValidatedConfig, effective cut and scope, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Same text in editions stays disjoint.
