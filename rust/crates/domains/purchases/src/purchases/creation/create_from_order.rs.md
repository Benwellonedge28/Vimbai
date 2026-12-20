<!-- Create from released order; planned design only, no implementation claimed. -->

# Ownership

This file owns Create acquisition intent against exact qualified order release.

# Does not own

This file does not own Order issue or agreement capacity authority.

# Invariants

Consume qualified remainder only once with expected-state check

# Integration

~~~text
Procurement release and admitted remainder fact
   ↓
Create from released order
   ↓
Purchase draft and allocation
~~~

# Scalability

Index future lookups by release and operation

# Determinism

Preserve original operation through lost reply

# Resource safety

Do not reconsume while unknown

# Errors

Stale residue or original outcome unknown

# Serialization

Release ref, amount with unit, original op

# Testing

**Proposed; NotRun.** Two attempts for final two units at most one applies
