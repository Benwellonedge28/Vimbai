<!-- Explain known zero versus unknown scope; planned design only, no implementation claimed. -->

# Ownership

This file owns explain known zero versus unknown scope for BoundPolicyRef, LimitState and as-of cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Quotes serve informational purpose only

# Integration

~~~text
Scoped BoundPolicyRef, LimitState and as-of cut
   ↓
Explain known zero versus unknown scope
   ↓
Authorized coverage inquiry review
~~~

# Scalability

Index scoped coverage inquiry at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing coverage inquiry and history.

# Serialization

Versioned scope, BoundPolicyRef, LimitState and as-of cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Zero clearly zero while missing basis unqualified.
