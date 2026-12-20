<!-- Scoped migration evidence validation; planned design only, no implementation claimed. -->

# Ownership

This file owns classify inconsistent history and identify needed recovery.

# Does not own

This file does not own automatically activating a repaired writer.

# Invariants

Matching row count with one reassigned stable identity is mismatch; revoke ends resumed pageable read.

# Integration

~~~text
Staged source refs and current grant
   ↓
Scoped migration evidence validation
   ↓
Migration reviewer
~~~

# Scalability

Page only authorized scoped evidence.

# Determinism

Pin frozen staging cut, live authorization separate.

# Resource safety

No exposure after revoke or partial-qualified activation.

# Errors

IdentityMismatch, DisclosureDenied.

# Serialization

Store reason and original source refs without private content.

# Testing

**Proposed; NotRun.** Wrong identity blocks; revoked pager returns no protected entries.
