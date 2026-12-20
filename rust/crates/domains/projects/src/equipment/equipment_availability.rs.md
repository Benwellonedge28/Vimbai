<!-- Equipment availability remains gated; planned design only, no implementation claimed. -->

# Ownership

This file owns classify available vs held under separate owner proof.

# Does not own

This file does not own operating equipment or accounting for asset.

# Invariants

Completed work but missing return-to-service receipt leaves unavailable for project resource use.

# Integration

~~~text
Qualified restriction and maintenance owner evidence
   ↓
Equipment availability remains gated
   ↓
Equipment request review
~~~

# Scalability

Page qualified assets by scope.

# Determinism

Pin exact version and current release cut.

# Resource safety

Unknown is not available for approval.

# Errors

AvailabilityUnverified.

# Serialization

Record hold and owner receipt presence separately.

# Testing

**Proposed; NotRun.** No release despite work completion, approved availability stays blocked.
