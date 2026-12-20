<!-- Constrain offline edits; planned design only, no implementation claimed. -->

# Ownership

This file owns Preserve scoped draft state and original operations.

# Does not own

This file does not own Authoritative completion and journal posting.

# Invariants

Draft must never project release

# Integration

~~~text
Local client record and authorization service
   ↓
Constrain offline edits
   ↓
Sync reconciliation
~~~

# Scalability

Bound local queues through configured quotas

# Determinism

Stable semantic payload across retry

# Resource safety

Do not stage private owner credentials

# Errors

Unknown response resolves original before retry

# Serialization

Device generation, original op and draft status

# Testing

**Proposed; NotRun.** Restart offline and remain pending on revoked permission
