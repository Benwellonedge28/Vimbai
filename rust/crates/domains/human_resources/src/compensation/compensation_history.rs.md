<!-- Historical rate and amount continuity; planned design only, no implementation claimed. -->

# Ownership

This file owns present closed compensation and later adjustment separately.

# Does not own

This file does not own amending original payroll.

# Invariants

USD240 original and USD20 later adjustment request remain independent; neither proves settlement or posting.

# Integration

~~~text
Frozen original run link and qualified correction
   ↓
Historical rate and amount continuity
   ↓
Compensation history read
~~~

# Scalability

Page immutable revisions by worker scope.

# Determinism

Pin effective and recorded timestamps.

# Resource safety

No latest-rate recomputation of past gross.

# Errors

CoverageMissing.

# Serialization

Separate original and adjustment Money/proof roles.

# Testing

**Proposed; NotRun.** Later approved 26h doesn't overwrite original amount.
