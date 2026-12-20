<!-- Framework concurrent calls; planned design only, no implementation claimed. -->

# Ownership

This file owns reserve exact framework ceiling capacity.

# Does not own

This file does not own recognition of liability or inventory.

# Invariants

Two eight-unit calloffs against twelve-unit ceiling at same revision yield at most one exact admitted intent.

# Integration

~~~text
Framework revision, qualified authority and exact units
   ↓
Framework concurrent calls
   ↓
Order initiation
~~~

# Scalability

Serialize per ceiling key while independent frameworks proceed.

# Determinism

Consume capacity once with owner compare-and-swap.

# Resource safety

No silent truncation, dual winners or payable effect.

# Errors

StaleRevision and CeilingExceeded differ.

# Serialization

Preserve exact terms and original calloff receipt.

# Testing

**Proposed; NotRun.** Race 8 plus 8 against 12; no payable inferred.
