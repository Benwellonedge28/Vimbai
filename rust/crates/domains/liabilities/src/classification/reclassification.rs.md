<!-- Reclassify on a new immutable liability cut; planned design only, no implementation claimed. -->

# Ownership

This file owns prospective classification transition paired to existing obligation.

# Does not own

This file does not own recognition or settlement effects.

# Invariants

Require effective date and frozen classification rule; preserve previous revision read

# Integration

~~~text
Authorized classification assessment
   ↓
Reclassify on a new immutable liability cut
   ↓
Liability reporting
~~~

# Scalability

Copy only changed classifications and keep revisioned pointers

# Determinism

Stable rule edition and effective cut

# Resource safety

No rewrite of already issued report

# Errors

RevisionConflict on stale classification

# Serialization

LiabilityId, former/current class, revision and effective cut

# Testing

**Proposed; NotRun.** Revision 3 update leaves revision 2 published view unchanged.
