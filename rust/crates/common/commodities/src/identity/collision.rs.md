<!-- Commodity grade identity collision; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying conflicts among stable grade or commodity identities with shared labels.

# Does not own

This file does not own approving interchangeability or changing stock.

# Invariants

Equal nicknames do not merge approved identities; require independently reviewed alias evidence to resolve ambiguity.

# Integration

~~~text
Scoped grade registry and local aliases
   ↓
Commodity grade identity collision
   ↓
Catalogue classification
~~~

# Scalability

Index by namespace and pin versioned candidate page.

# Determinism

Use stable grade refs to order candidates, not arrival time.

# Resource safety

No cross-scope metadata leakage.

# Errors

AmbiguousGrade and ConflictingIdentity differ.

# Serialization

Store stable IDs, original label and scope separately.

# Testing

**Proposed; NotRun.** Two grades called Standard remain distinct; nickname-only assignment is blocked.
