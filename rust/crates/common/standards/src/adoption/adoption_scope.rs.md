<!-- Purpose- and jurisdiction-bound adoption; planned design only, no implementation claimed. -->

# Ownership

This file owns capturing exact entities/jurisdictions covered by an adopted edition.

# Does not own

This file does not own creating legal decisions or certifying conformance.

# Invariants

Adopting authority and published source may differ. Adopted coverage never extends beyond stated adopter scope or period.

# Integration

~~~text
Qualified publisher edition and adopter evidence
   ↓
Purpose- and jurisdiction-bound adoption
   ↓
Rule scope review
~~~

# Scalability

Page narrow entity/start/end matches without scanning private sources.

# Determinism

Freeze adoption revision, scope and effective dates.

# Resource safety

Fail closed when reach of authority cannot be qualified.

# Errors

OutOfScope, AdoptionUnresolved and NotYetEffective differ.

# Serialization

Record publisher edition, adopter refs, authorized scope and dates.

# Testing

**Proposed; NotRun.** A local July adoption effective August has no July applicability for its named scope.
