<!-- Transport acceptance without processing; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying a transport acknowledgment for the exact delivery attempt.

# Does not own

This file does not own claiming consumer application or approving retry.

# Invariants

Delivery acknowledgment cannot prove the receiving consumer applied the underlying operation.

# Integration

~~~text
Transport delivery attempt evidence
   ↓
Transport acceptance without processing
   ↓
Delivery history
~~~

# Scalability

Page evidence by delivery ID.

# Determinism

Pin adapter mapping and attempt identity.

# Resource safety

Check scope before exposing normalized status.

# Errors

EvidenceMismatch and Unknown are not TransportAccepted.

# Serialization

Record original delivery ID and attempt, with separate effect receipt.

# Testing

**Proposed; NotRun.** Transport accepts but consumer cannot apply: show only transport acceptance.
