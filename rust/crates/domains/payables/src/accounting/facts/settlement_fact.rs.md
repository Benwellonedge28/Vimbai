<!-- Recognize only applied evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed applied settlement fact.

# Does not own

This file does not own Executing payment.

# Invariants

Observed bank row is not admitted application; exact source capacity must be available.

# Integration

~~~text
AP allocation receipt
   ↓
Recognize only applied evidence
   ↓
Accounting intake
~~~

# Scalability

Page application sources.

# Determinism

Pin versions.

# Resource safety

No duplicate reduce.

# Errors

SourceConsumed.

# Serialization

Observed and applied refs.

# Testing

**Proposed; NotRun.** Observed USD30 leaves USD100; after applied once USD70.
