<!-- Link correction separately; planned design only, no implementation claimed. -->

# Ownership

This file owns Original reversal relation.

# Does not own

This file does not own Deleting original invoice.

# Invariants

Original survives; require correction scope and disallow reversal inference from draft.

# Integration

~~~text
Approved corrective fact
   ↓
Link correction separately
   ↓
Accounting review
~~~

# Scalability

Page lineage.

# Determinism

Pin exact target.

# Resource safety

No silent overwrite.

# Errors

ReversalUnqualified.

# Serialization

Original and correction keys.

# Testing

**Proposed; NotRun.** Credit draft USD10 no change to original USD100.
