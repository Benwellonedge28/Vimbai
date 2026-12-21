<!-- Preserve quantities across conversion bases; planned design only, no implementation claimed. -->

# Ownership

This file owns exact unit amounts and basis revision for interests.

# Does not own

This file does not own corporate action authorization.

# Invariants

A split maps exact new unit basis without replacing historical measurement

# Integration

~~~text
Qualified split decision
   ↓
Preserve quantities across conversion bases
   ↓
Registered positions
~~~

# Scalability

Calculate bounded pages per issuer and class

# Determinism

Fixed conversion ratio and recorded basis

# Resource safety

Reject conversion without qualified terms

# Errors

QuantityBasisConflict

# Serialization

Quantity, unit basis edition and source revision

# Testing

**Proposed; NotRun.** Valid 2-for-1 yields 20 from 10 while prior 10 remains readable.
