<!-- Administrative metadata without access grants; planned design only, no implementation claimed. -->

# Ownership

This file owns historical administrative owner refs and revision visibility annotations.

# Does not own

This file does not own tenancy policy or current permissions.

# Invariants

Historical registration does not qualify current access to content or metadata.

# Integration

~~~text
Document intake and administrative source
   ↓
Administrative metadata without access grants
   ↓
Scoped audit reader
~~~

# Scalability

Index by Book/document revision.

# Determinism

Freeze historical effective cut.

# Resource safety

Minimize exposed actor metadata and authorize current reader.

# Errors

Withheld and NoOwnerEvidence differ internally.

# Serialization

Store opaque owner ref, purpose and revision cut.

# Testing

**Proposed; NotRun.** Revoked historical owner cannot read current bytes from metadata.
