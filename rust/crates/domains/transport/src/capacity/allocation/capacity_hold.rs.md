<!-- Accessible capacity hold bound to window; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify original administrative reservation hold.

# Does not own

This file does not own scheduling or operating services.

# Invariants

Three slots with one accessible slot cannot produce two holders; 09–10 independent of 08–09.

# Integration

~~~text
Scoped resource and exact interval claim
   ↓
Accessible capacity hold bound to window
   ↓
Reservation owner
~~~

# Scalability

Partition independent resource windows.

# Determinism

Use half-open intervals and atomic expected revision.

# Resource safety

Unknown owner outcome neither frees nor recreates hold.

# Errors

CapacityConflict, UnknownHold.

# Serialization

Store scoped claim, slot and owner outcome.

# Testing

**Proposed; NotRun.** Race two contenders and observe one qualified hold.
