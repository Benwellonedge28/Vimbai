<!-- Exact partial service read; planned design only, no implementation claimed. -->

# Ownership

This file owns show requested, delivered, accepted, and held independently.

# Does not own

This file does not own triggering billing or auto review.

# Invariants

10 requested,7 delivered,6 accepted,1 review,3 undelivered,4 not accepted.

# Integration

~~~text
Independent coverage owner refs
   ↓
Exact partial service read
   ↓
Service dashboard
~~~

# Scalability

Page each proof role under consistent cut.

# Determinism

Pin service edition and recipient.

# Resource safety

Do not reaggregate missing contexts.

# Errors

CoverageIncomplete.

# Serialization

Keep six qualifier roles and proof references.

# Testing

**Proposed; NotRun.** All exact roles display separately after replay.
