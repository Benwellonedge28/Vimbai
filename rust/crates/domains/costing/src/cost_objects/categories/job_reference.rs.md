<!-- Owner-qualified job reference; planned design only, no implementation claimed. -->

# Ownership

This file owns typed binding to an externally owned scoped job.

# Does not own

This file does not own job lifecycle or posting eligibility alone.

# Invariants

Two equal amounts are incomparable without equal job and source identity; owner durable receipt is separate from validated assignment.

# Integration

~~~text
Job owner and cost capture
   ↓
Owner-qualified job reference
   ↓
Cost candidate and Accounting review
~~~

# Scalability

Resolve by exact scoped ID, never broad name scan.

# Determinism

Pin source revision and owning job proof.

# Resource safety

Reject foreign or substituted job before capture.

# Errors

WrongJob, ReceiptMissing.

# Serialization

Emit job owner, external ID and revision plus separate receipt reference.

# Testing

**Proposed; NotRun.** Two equal values linked to different jobs do not reconcile; candidate without receipt remains unposted.
