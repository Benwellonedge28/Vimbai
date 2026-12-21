<!-- Authorized tracking projection; planned design only, no implementation claimed. -->

# Ownership

This file owns filter participant and stale status per viewer.

# Does not own

This file does not own editing custody or contacting participants.

# Invariants

At pinned authorized cut incomplete pages do not certify delivery and stale source remains stale.

# Integration

~~~text
Viewer grant and qualified tracking snapshot
   ↓
Authorized tracking projection
   ↓
Participant tracking view
~~~

# Scalability

Filter before cursor and counts.

# Determinism

Bind cursor to cut and viewer scope.

# Resource safety

Avoid unrelated participant metadata leaks.

# Errors

ScopeRevoked, CoverageIncomplete.

# Serialization

Store view scope and qualified status.

# Testing

**Proposed; NotRun.** 501 records stay on original authorized cut as later facts arrive.
