<!-- Transport carrier confirmation link; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify original owner booking evidence for a consignment.

# Does not own

This file does not own issuing external transport instructions.

# Invariants

Accepted consignment with no carrier confirmation retains only service request.

# Integration

~~~text
Service request and optional Transport booking receipt
   ↓
Transport carrier confirmation link
   ↓
Logistics booking projection
~~~

# Scalability

Resolve refs in scoped batches.

# Determinism

Match order edition and carrier identity.

# Resource safety

Missing proof cannot advance pickup.

# Errors

CarrierConfirmationMissing, ReceiptMismatch.

# Serialization

Preserve local and carrier references independently.

# Testing

**Proposed; NotRun.** One accepted request, no trip confirmation when receipt absent.
