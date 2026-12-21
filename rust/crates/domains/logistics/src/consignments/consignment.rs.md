<!-- Consignment acceptance boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped consignment and accepted service-request lineage.

# Does not own

This file does not own confirming carrier pickup or issuing trip instructions.

# Invariants

One accepted consignment records one service request; absent Transport confirmation leaves trip and pickup unverified.

# Integration

~~~text
Authoritative request revision and acceptance
   ↓
Consignment acceptance boundary
   ↓
Consignment projection
~~~

# Scalability

Page by Book and occurrence.

# Determinism

Pin service edition and stable request identity.

# Resource safety

Never promote carrier flags or repeat creation on replay.

# Errors

CarrierReceiptMissing and RequestConflict.

# Serialization

Retain trip reference only if verified.

# Testing

**Proposed; NotRun.** Accept twice with original identity and no carrier receipt; one request and no confirmed pickup.
