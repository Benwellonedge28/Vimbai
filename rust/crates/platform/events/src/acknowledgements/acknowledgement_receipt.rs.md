<!-- Acknowledgment separate from committed consumer effect; planned design only, no implementation claimed. -->

# Ownership

This file owns record minimal receipt refs for checkpoint qualification.

# Does not own

This file does not own claiming business application from ACK.

# Invariants

Consumer owner effect for event7 survives lost ACK; original readback keeps one apply.

# Integration

~~~text
Consumer effect proof and optional ACK
   ↓
Acknowledgment separate from committed consumer effect
   ↓
Checkpoint review
~~~

# Scalability

Index by original event and consumer scope.

# Determinism

Pin exact actor and committed effect version.

# Resource safety

Late ACK never contributes a second application.

# Errors

AcknowledgmentUnknown, ReceiptMismatch.

# Serialization

Retain delivery ACK and durable consumer result separately.

# Testing

**Proposed; NotRun.** Redeliver event7; qualified checkpoint advances at most once.
