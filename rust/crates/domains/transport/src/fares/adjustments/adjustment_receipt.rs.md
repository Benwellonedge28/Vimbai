<!-- Scoped fare adjustment proof; planned design only, no implementation claimed. -->

# Ownership

This file owns bind independent recognition receipt to revision.

# Does not own

This file does not own moving or collecting funds.

# Invariants

USD5 proposal unrecognized leaves USD30; recognized adjustment may make USD25 charge but still no payment evidence.

# Integration

~~~text
Original fare and owner-recognized adjustment receipt
   ↓
Scoped fare adjustment proof
   ↓
Fare read model
~~~

# Scalability

Resolve exact revision linkage in batches.

# Determinism

Verify currency, direction and amount.

# Resource safety

Never treat collection unknown as zero.

# Errors

AdjustmentUnverified, MoneyScopeMismatch.

# Serialization

Keep proposal and recognized revisions separately.

# Testing

**Proposed; NotRun.** With and without proof gives USD25 vs USD30; payment remains unknown.
