<!-- Identify qualified billing effect; planned design only, no implementation claimed. -->

# Ownership

This file owns Immutable run outcome.

# Does not own

This file does not own Payout or provider charge.

# Invariants

Covered completed action records exact source units; tick alone not receipt.

# Integration

~~~text
Billing owner
   ↓
Identify qualified billing effect
   ↓
Invoice intake
~~~

# Scalability

Page by run identity.

# Determinism

Pin accepted quantity and digest.

# Resource safety

Do not double issue.

# Errors

OutcomeUnknown.

# Serialization

Run, covered inputs and owner receipt.

# Testing

**Proposed; NotRun.** Ten observed seven accepted USD14; repeat tick no new issue.
