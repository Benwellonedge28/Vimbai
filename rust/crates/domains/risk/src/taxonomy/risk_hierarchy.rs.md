<!-- Restrict inherited threshold context to same Book; planned design only, no implementation claimed. -->

# Ownership

This file owns restrict inherited threshold context to same book for NodeId, HierarchyRev and parent scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No inheritance across Books

# Integration

~~~text
Scoped NodeId, HierarchyRev and parent scope
   ↓
Restrict inherited threshold context to same Book
   ↓
Authorized risk hierarchy review
~~~

# Scalability

Index scoped risk hierarchy at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing risk hierarchy and history.

# Serialization

Versioned scope, NodeId, HierarchyRev and parent scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Same category context never borrows foreign policy.
