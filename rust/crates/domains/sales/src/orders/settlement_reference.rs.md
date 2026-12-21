<!-- Sales contract: settlement reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Link independent settlement observations.

# Does not own

This file does not own Payment execution.

# Invariants

Invoice-labeled paid is not independent settlement proof

# Integration

~~~text
Authorized payment observation and invoice ref
   ↓
Sales contract: settlement reference
   ↓
Order read model
~~~

# Scalability

Fetch exact settlement IDs

# Determinism

Original amount and cut retained

# Resource safety

No custody instructions

# Errors

Missing verified evidence yields unknown

# Serialization

Evidence source and payment observer ID

# Testing

**Proposed; NotRun.** Local paid status with no payment fact remains unconfirmed
