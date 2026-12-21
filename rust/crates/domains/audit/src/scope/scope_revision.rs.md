<!-- Engagement scope revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns separate immutable approved scope editions and their predecessor edges.

# Does not own

This file does not own granting membership or closing engagements.

# Invariants

An E2 scope revision does not rewrite E1 evidence, and changing scope requires separate reviewed qualification.

# Integration

~~~text
Authorized engagement scope proposal
   ↓
Engagement scope revisions
   ↓
Audit planning and historical readers
~~~

# Scalability

Page revisions per engagement.

# Determinism

Freeze exact edition and effective cutoff.

# Resource safety

Original scope records remain read-only.

# Errors

UnauthorizedScope, ReviewMissing and UnknownPredecessor differ.

# Serialization

Store engagement, old/new scoped revisions, approver evidence and effective cut.

# Testing

**Proposed; NotRun.** Same display name in E1 and E2 cannot transfer work; qualified new revision preserves E1.
