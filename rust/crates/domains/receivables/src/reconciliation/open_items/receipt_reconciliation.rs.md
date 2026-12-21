<!-- Reconcile original receipt and actual effect; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent application readback.

# Does not own

This file does not own Executing provider transfer.

# Invariants

Treat observed plus qualified application as separate stages and preserve original receipt once.

# Integration

~~~text
Receipt and AP-independent AR owner result
   ↓
Reconcile original receipt and actual effect
   ↓
AR review
~~~

# Scalability

Page exact receipt IDs.

# Determinism

Pin applied revision.

# Resource safety

Never reapply on read.

# Errors

OutcomeUnknown.

# Serialization

Observation and original application IDs.

# Testing

**Proposed; NotRun.** After lost reply original remains USD70, not USD40.
