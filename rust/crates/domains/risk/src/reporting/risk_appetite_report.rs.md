<!-- Show each Book's approved risk limits and cut; planned design only, no implementation claimed. -->

# Ownership

This file owns show each book's approved risk limits and cut for BookScope, PolicyEdition and approved threshold.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Don't join equivalence by same exposure

# Integration

~~~text
Scoped BookScope, PolicyEdition and approved threshold
   ↓
Show each Book's approved risk limits and cut
   ↓
Authorized risk appetite report review
~~~

# Scalability

Index scoped risk appetite report at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing risk appetite report and history.

# Serialization

Versioned scope, BookScope, PolicyEdition and approved threshold, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two Books keep independent appetites.
