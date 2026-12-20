<!-- Resume original service result; planned design only, no implementation claimed. -->

# Ownership

This file owns recover exact admitted local service operation after interruption.

# Does not own

This file does not own creating a second service request.

# Invariants

Same intent returns original result; changed intent conflict. Unavailable downstream receipt leaves pending.

# Integration

~~~text
Scoped operation and accepted local receipt
   ↓
Resume original service result
   ↓
Service recovery
~~~

# Scalability

Read owner by original ID with bounded resume.

# Determinism

Pin expected local revision and semantic digest.

# Resource safety

Unknown is not authorization to resend.

# Errors

OperationUnknown, PayloadConflict.

# Serialization

Persist original owner result and unresolved slice separately.

# Testing

**Proposed; NotRun.** Loss after commit produces one result and no duplicate dispatch.
