<!-- Retain explicit policy exclusion evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns retain explicit policy exclusion evidence for ExclusionRef and bound terms revision.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Missing evidence not presumed applicable

# Integration

~~~text
Scoped ExclusionRef and bound terms revision
   ↓
Retain explicit policy exclusion evidence
   ↓
Authorized exclusion review
~~~

# Scalability

Page indexed exclusion records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior exclusion status and immutable history.

# Serialization

Versioned scope, ExclusionRef and bound terms revision, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Zero bound limit distinct from excluded or unknown.
