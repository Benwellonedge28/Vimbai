<!-- Original service request facts; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve asked quantity and accepted evidence separately.

# Does not own

This file does not own granting service execution from request.

# Invariants

Q rev3 ten requested doesn't imply seven delivered or six accepted until independent evidence.

# Integration

~~~text
Approved request and separate provider/beneficiary refs
   ↓
Original service request facts
   ↓
Service intake
~~~

# Scalability

Page stable request references.

# Determinism

Freeze original revision and exact units.

# Resource safety

No missing evidence interpreted as zero or accepted.

# Errors

DeliveryUnverified.

# Serialization

Retain requested amount and eligibility proof statuses.

# Testing

**Proposed; NotRun.** Show 10 requested with delivery absence distinct.
