<!-- Fixed cost behaviour axis; planned design only, no implementation claimed. -->

# Ownership

This file owns classification of fixed cost under a stated activity band.

# Does not own

This file does not own traceability classification or accounting treatment.

# Invariants

Fixed means amount remains fixed across the approved relevant range, not direct cost

# Integration

~~~text
Measured activity and cost policy
   ↓
Fixed cost behaviour axis
   ↓
Cost classifier
~~~

# Scalability

process sparse activity bands independently

# Determinism

pin period, relevant range and policy revision

# Resource safety

reject incompatible quantities before classifier

# Errors

RangeUnknown, UnitMismatch

# Serialization

signed classification tuple with axis tag

# Testing

**Proposed; NotRun.** Factory lease is fixed in band and can remain indirect.
