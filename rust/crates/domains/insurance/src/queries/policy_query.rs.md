<!-- Use scoped policy lookup without foreign disclosure; planned design only, no implementation claimed. -->

# Ownership

This file owns use scoped policy lookup without foreign disclosure for PolicyId, BookScope and current authority.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Same-party appearance cannot broaden search

# Integration

~~~text
Scoped PolicyId, BookScope and current authority
   ↓
Use scoped policy lookup without foreign disclosure
   ↓
Authorized policy query review
~~~

# Scalability

Index scoped policy query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing policy query and history.

# Serialization

Versioned scope, PolicyId, BookScope and current authority, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Book A agent sees no cross-Book policy details.
