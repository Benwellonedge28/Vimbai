<!-- Destination receipt versus inspection; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify received custody quantity independently of acceptance.

# Does not own

This file does not own creating inventory effects or accepting stock.

# Invariants

Ten dispatched, eight received, seven accepted; receipt confirms eight not ten or seven.

# Integration

~~~text
Original dispatch and independent warehouse receipt
   ↓
Destination receipt versus inspection
   ↓
Inbound status projection
~~~

# Scalability

Page exact shipment slices.

# Determinism

Pin location, receipt revision and unit.

# Resource safety

Do not substitute carrier claims for warehouse receipt.

# Errors

ReceiptUnverified, LocationMismatch.

# Serialization

Record exact received quantity and source IDs.

# Testing

**Proposed; NotRun.** Assert 8 custody received and 1 received-unaccepted.
