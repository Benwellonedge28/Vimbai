<!-- Require measured package context; planned design only, no implementation claimed. -->

# Ownership

This file owns require measured package context for PackageCode, required measurement and LotEvidence.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Variable package has no qualified unit quantity without measured lot data

# Integration

~~~text
Scoped PackageCode, required measurement and LotEvidence
   ↓
Require measured package context
   ↓
Authorized measurement requirement view
~~~

# Scalability

Index by scoped measurement requirement key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for measurement requirement.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, PackageCode, required measurement and LotEvidence, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** An unmeasured carton remains unresolved.
