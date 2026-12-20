<!-- Administrative rental-return record; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify scope and prior usage history of return.

# Does not own

This file does not own charging for rental or directing movement.

# Invariants

Earlier condition/usage facts survive recorded rental return; closure status is not payment evidence.

# Integration

~~~text
Qualified accepted return and original rental revision
   ↓
Administrative rental-return record
   ↓
Rental history projection
~~~

# Scalability

Page historical usage slices without overwrites.

# Determinism

Pin exact return date, scope and original record.

# Resource safety

No implied cash or public disclosure.

# Errors

ReturnNotVerified and SettlementUnknown.

# Serialization

Keep source and return references separate.

# Testing

**Proposed; NotRun.** Accepted return preserves earlier usage; payment remains unknown.
