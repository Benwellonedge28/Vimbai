<!-- Strategy and work authorization separation; planned design only, no implementation claimed. -->

# Ownership

This file owns record intended work sequencing after review.

# Does not own

This file does not own authorizing start automatically.

# Invariants

Even to qualified plan strategy, work waits on independently witnessed release.

# Integration

~~~text
Approved candidate plan and optional release proof
   ↓
Strategy and work authorization separation
   ↓
Project planning read
~~~

# Scalability

Page strategy work references.

# Determinism

Pin plan and release editions separately.

# Resource safety

Hold even if all planning fields complete.

# Errors

ReleaseUnverified.

# Serialization

Store intended strategy and separate release status.

# Testing

**Proposed; NotRun.** Complete candidate does not dispatch work.
