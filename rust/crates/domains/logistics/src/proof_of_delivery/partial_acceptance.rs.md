<!-- Exact partial delivery; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify accepted destination quantities.

# Does not own

This file does not own changing original dispatch or creating financial effect.

# Invariants

Ten dispatched, eight received, seven accepted means one received not accepted and two without receipt.

# Integration

~~~text
Original dispatch, receipt and acceptance evidence
   ↓
Exact partial delivery
   ↓
Fulfilment projection
~~~

# Scalability

Page coverage by custody slice.

# Determinism

Bind same scope and original shipment revision.

# Resource safety

No accept-from-delivery inference.

# Errors

ReceiptMissing and PendingAcceptance.

# Serialization

Serialize all three measures, units and IDs.

# Testing

**Proposed; NotRun.** Confirm 10/8/7 and both remainders stay distinct.
