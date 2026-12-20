<!-- Partial supplier acceptance; planned design only, no implementation claimed. -->

# Ownership

This file owns record admitted acceptance and unresolved portions.

# Does not own

This file does not own matching authority or AP recognition.

# Invariants

Twelve ordered, ten received, nine accepted, one held; nine at USD2.50 qualifies USD22.50 basis, not USD25 payable.

# Integration

~~~text
Receipt, inspected dispositions and order terms
   ↓
Partial supplier acceptance
   ↓
Matching candidate planner
~~~

# Scalability

Page by exact receipt slices.

# Determinism

Compare qualified native units and frozen terms.

# Resource safety

No allocated quantities for held stock by default.

# Errors

InspectionHeld and MissingReceipt distinct.

# Serialization

Keep each source quantity, state and owner receipt.

# Testing

**Proposed; NotRun.** Verify USD2.50 unmatched residual and no automatic payment.
