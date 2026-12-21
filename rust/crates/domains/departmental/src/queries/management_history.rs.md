<!-- Profile-independent historical result; planned design only, no implementation claimed. -->

# Ownership

This file owns read manager assignments by dated scope and qualified permission.

# Does not own

This file does not own creating or altering role grants.

# Invariants

Profile change leaves assignments, IDs and permissions unchanged for historical view.

# Integration

~~~text
Original appointment scopes and live grants
   ↓
Profile-independent historical result
   ↓
Management history page
~~~

# Scalability

Page under authorized pinned cut.

# Determinism

Keep effective relation and current visibility separate.

# Resource safety

Revoked reads get no prior private records.

# Errors

HistoryUnauthorized.

# Serialization

Serialize approved original scoped refs only.

# Testing

**Proposed; NotRun.** After profile change earlier appointment reads same for authorized user.
