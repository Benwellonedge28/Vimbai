<!-- Stage gate exact scope; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify approved stage transition decision.

# Does not own

This file does not own applying transition directly.

# Invariants

Consulted acknowledgement for rev2 does not advance gate; approval rev2 can't activate rev3.

# Integration

~~~text
Stage decision and expected version
   ↓
Stage gate exact scope
   ↓
Transition owner
~~~

# Scalability

Index decisions by stage and edition.

# Determinism

Match digest and gate identity.

# Resource safety

No implicit approvals from role label.

# Errors

ApprovalMissing, RevisionMismatch.

# Serialization

Store acknowledged vs approved decisions separately.

# Testing

**Proposed; NotRun.** Acknowledge rev2; no advance and rev3 invalid.
