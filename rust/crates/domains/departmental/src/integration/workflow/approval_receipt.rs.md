<!-- Current workflow authority boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns verify scoped receipt for proposed local effect.

# Does not own

This file does not own creating roles or granting appointment.

# Invariants

Old approval near expired appointment cannot authorize 12:01, nor can different Book current grant.

# Integration

~~~text
Versioned approval plus active appointment and live scope
   ↓
Current workflow authority boundary
   ↓
Department action admission
~~~

# Scalability

Lookup by exact original receipt scope.

# Determinism

Match action time, Book and revision independently.

# Resource safety

Deny without other Book metadata.

# Errors

AppointmentExpired, ApprovalMismatch.

# Serialization

Record safe typed denial and private approval refs.

# Testing

**Proposed; NotRun.** 12:01 attempted action after expiry leaves no effect.
