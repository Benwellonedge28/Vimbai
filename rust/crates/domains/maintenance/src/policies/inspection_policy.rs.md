<!-- Qualify inspection requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns Declare required inspection record types for work acceptance.

# Does not own

This file does not own Performance of inspection or operational release.

# Invariants

Failed inspection cannot be replaced by closure status

# Integration

~~~text
Versioned policy and inspection evidence
   ↓
Qualify inspection requirements
   ↓
Maintenance clearance review
~~~

# Scalability

Read exact evidence not full inspection history

# Determinism

Pin policy revision for evaluation

# Resource safety

No actual testing or operation

# Errors

Required failed or missing proof blocks

# Serialization

Inspection proof kind and status ref

# Testing

**Proposed; NotRun.** Close work order with failed check and remain unavailable
