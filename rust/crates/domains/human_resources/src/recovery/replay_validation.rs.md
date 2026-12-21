<!-- Current authority checks queued replay; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify intent unchanged and original owner outcome before allowed resume.

# Does not own

This file does not own initiating new payroll or access action.

# Invariants

Stale revoked offline assignment cannot apply; committed original after lost reply can be read with current authority.

# Integration

~~~text
Pending operation, digest and live grant
   ↓
Current authority checks queued replay
   ↓
Replay gate
~~~

# Scalability

Page distinct scoped proposal IDs.

# Determinism

Pin original semantic intent; require current access independently.

# Resource safety

No out-of-scope proof reuse.

# Errors

ReplayRevoked, PayloadConflict.

# Serialization

Record exact original/request/result IDs distinct.

# Testing

**Proposed; NotRun.** Revoke queued action; no effects, original admitted reconciliation separately.
