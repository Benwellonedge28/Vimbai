<!-- Live authorization on read resume; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify administrative cursor resumption only.

# Does not own

This file does not own restoring revoked rights or publishing.

# Invariants

Authorized reconnect catches up retained original scope; revoked consumer cannot learn existence.

# Integration

~~~text
Retained cursor and live subscriber permission
   ↓
Live authorization on read resume
   ↓
Subscription reads
~~~

# Scalability

Bound replay page work and available retention window.

# Determinism

Pin scope and snapshot, current authorization separately.

# Resource safety

No metadata or records on revoked resume.

# Errors

ScopeRevoked, CursorExpired.

# Serialization

Keep original cursor and allowed cut values.

# Testing

**Proposed; NotRun.** Resume once authorized, then revoke and deny with no existence leak.
