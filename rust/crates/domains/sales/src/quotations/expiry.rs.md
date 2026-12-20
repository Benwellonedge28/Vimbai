<!-- Sales contract: expiry; planned design only, no implementation claimed. -->

# Ownership

This file owns Evaluate expiration of a named quote.

# Does not own

This file does not own Clock authority.

# Invariants

Exact expiry cutoff tested at trusted evaluation time, not cached device time

# Integration

~~~text
Validity interval and trusted context
   ↓
Sales contract: expiry
   ↓
Quote admission
~~~

# Scalability

Constant-time interval check per edition

# Determinism

Half-open interval at exact bound

# Resource safety

No date fallback on invalid clock context

# Errors

Expired versus missing cutoff

# Serialization

Effective expires-at and zone policy

# Testing

**Proposed; NotRun.** Same quote valid just before cutoff and not at cutoff
