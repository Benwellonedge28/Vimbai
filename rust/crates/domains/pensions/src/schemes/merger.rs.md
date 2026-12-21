<!-- Keep old and proposed scheme identities independently; planned design only, no implementation claimed. -->

# Ownership

This file owns keep old and proposed scheme identities independently for PriorSchemeIds, remap evidence and expected owner scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Administrative proposal does not commit membership changes

# Integration

~~~text
Scoped PriorSchemeIds, remap evidence and expected owner scope
   ↓
Keep old and proposed scheme identities independently
   ↓
Authorized merger review
~~~

# Scalability

Index scoped merger at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing merger and history.

# Serialization

Versioned scope, PriorSchemeIds, remap evidence and expected owner scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Changed member link blocks migration.
