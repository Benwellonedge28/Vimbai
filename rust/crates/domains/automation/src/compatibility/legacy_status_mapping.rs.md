<!-- Preserve and label mapped legacy outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns map existing labels to typed historical compatibility projections.

# Does not own

This file does not own creating application proofs.

# Invariants

Historical Complete stays visible; missing owner receipt stays unqualified no matter matching stats.

# Integration

~~~text
Legacy status edition and proof field availability
   ↓
Preserve and label mapped legacy outcome
   ↓
Compatibility reader
~~~

# Scalability

Page legacy rows without broadening new filters.

# Determinism

Freeze mapping revision.

# Resource safety

No silent Applied default.

# Errors

LegacyOnly, OwnerProofMissing.

# Serialization

Emit original label and qualification class.

# Testing

**Proposed; NotRun.** Legacy Complete with missing source proof doesn't show Applied.
