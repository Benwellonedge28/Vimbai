<!-- Audience-bound disclosure proof; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify precise current event-view audience.

# Does not own

This file does not own sending cross-Book traffic.

# Invariants

Cross-Book audience is not implicit from shared operation; requires explicit approved scoped audience.

# Integration

~~~text
Current audience and selected event refs
   ↓
Audience-bound disclosure proof
   ↓
Internal export validation
~~~

# Scalability

Filter scope prior to pages/counters.

# Determinism

Bind approval to view, revision and audience.

# Resource safety

Never expose values on revoked/invalid slice.

# Errors

DisclosureDenied, AudienceMismatch.

# Serialization

Store only how audience was qualified, not protected fields.

# Testing

**Proposed; NotRun.** Shared op across Books does not qualify fanout.
