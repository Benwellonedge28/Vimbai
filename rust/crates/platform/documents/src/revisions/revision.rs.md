<!-- Immutable document revision identity; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped identity and parent linkage for an admitted revision.

# Does not own

This file does not own issuance and delivery.

# Invariants

An admitted revision cannot be rebound to different bytes.

# Integration

~~~text
Draft assembler
   ↓
Immutable document revision identity
   ↓
Lifecycle coordinator
~~~

# Scalability

Page scoped revisions.

# Determinism

Use canonical revision and parent identity.

# Resource safety

Do not copy document content into the revision index.

# Errors

RevisionMismatch differs from MissingParent.

# Serialization

Store scoped revision, parent and content integrity reference.

# Testing

**Proposed; NotRun.** Reusing a revision ID with changed bytes refuses and preserves originals.
