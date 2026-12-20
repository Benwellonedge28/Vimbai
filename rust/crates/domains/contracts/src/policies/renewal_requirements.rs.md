<!-- Renewal acknowledgement qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns require operative acknowledgement before qualifying renewal.

# Does not own

This file does not own network delivery or automatic execution.

# Invariants

Transport accepted is not operative acknowledgement. Keep attempt and renewal effect distinct

# Integration

~~~text
Notice transport and acknowledgement owner
   ↓
Renewal acknowledgement qualification
   ↓
Renewal gate
~~~

# Scalability

resolve ack by original command ID

# Determinism

pin deadline and required acknowledgement type

# Resource safety

no duplicate renewal after failed ack lookup

# Errors

AcknowledgementUnknown, DeadlineElapsed

# Serialization

attempt status separate from operative effect

# Testing

**Proposed; NotRun.** Notice sent before deadline without acknowledgement stays unresolved; transport retry cannot renew twice.
