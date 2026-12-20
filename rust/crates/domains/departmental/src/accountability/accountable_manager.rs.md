<!-- Manager role versus temporary approval; planned design only, no implementation claimed. -->

# Ownership

This file owns represent accountable manager evidence without implied grants.

# Does not own

This file does not own granting Security or Payroll access.

# Invariants

A functional leadership appointment isn't scoped temporary action commitment approval.

# Integration

~~~text
Appointment and current owner decision
   ↓
Manager role versus temporary approval
   ↓
Department role view
~~~

# Scalability

Page manager scopes by original ID.

# Determinism

Pin effective interval and actor proof.

# Resource safety

Revoked or expired cannot approve actions.

# Errors

ManagerAuthorityUnverified.

# Serialization

Store manager appointment and optional delegated action receipt independently.

# Testing

**Proposed; NotRun.** Appointment present with absent grant cannot approve payroll action.
