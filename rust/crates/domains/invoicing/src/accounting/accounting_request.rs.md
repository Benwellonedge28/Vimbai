<!-- Submit qualified accounting request only; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact scoped intent.

# Does not own

This file does not own Posting authorization.

# Invariants

Request is not receipt; bind exact source edition before handoff.

# Integration

~~~text
Approved intake fact
   ↓
Submit qualified accounting request only
   ↓
Accounting
~~~

# Scalability

Bound queues.

# Determinism

Pin operation digest.

# Resource safety

No duplicate submission.

# Errors

StaleEvidence.

# Serialization

Intent and source revision.

# Testing

**Proposed; NotRun.** Before invoice update interrupt; no apparent posted state.
