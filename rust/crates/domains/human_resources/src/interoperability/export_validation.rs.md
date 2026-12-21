<!-- Portable record reauthorization; planned design only, no implementation claimed. -->

# Ownership

This file owns validate allowed export fields and current audience.

# Does not own

This file does not own delivering artifact or granting access.

# Invariants

Prepared bytes do not imply later disclosure; revoked audience gets no names, counts or links.

# Integration

~~~text
Staged schema/fields and current authorization
   ↓
Portable record reauthorization
   ↓
Export boundary
~~~

# Scalability

Check permission before each resumed output segment.

# Determinism

Bind field mask, artifact digest and exact audience.

# Resource safety

Do not allow stale grant from staged export.

# Errors

AccessRevoked, FieldNotAllowed.

# Serialization

Retain private qualification metadata only.

# Testing

**Proposed; NotRun.** Revoke after staging and ensure no counters or links leak.
