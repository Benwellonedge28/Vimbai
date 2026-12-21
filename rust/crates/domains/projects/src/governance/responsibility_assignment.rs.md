<!-- Governance assignment versus approval; planned design only, no implementation claimed. -->

# Ownership

This file owns record participant’s evidence role for scoped stage.

# Does not own

This file does not own creating privileges or signing decisions.

# Invariants

Responsible signoff and consulted acknowledgment are separately qualified; assignment doesn't execute stage.

# Integration

~~~text
Qualified governance role assignment and delivery receipt
   ↓
Governance assignment versus approval
   ↓
Stage participant view
~~~

# Scalability

Page roles with current visibility.

# Determinism

Pin role effective interval and decision edition.

# Resource safety

Avoid assigning write rights through lookup.

# Errors

RoleProofMissing.

# Serialization

Keep role, decision type and reference IDs separately.

# Testing

**Proposed; NotRun.** Consulted acknowledgment doesn't transition stage.
