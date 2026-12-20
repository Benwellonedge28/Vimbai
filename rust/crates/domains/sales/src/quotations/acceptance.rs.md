<!-- Sales contract: acceptance; planned design only, no implementation claimed. -->

# Ownership

This file owns Accept exact issued quote edition.

# Does not own

This file does not own Subsequent order issue.

# Invariants

Compare valid edition, digest and buyer proof before mutation

# Integration

~~~text
Issued quote and buyer evidence
   ↓
Sales contract: acceptance
   ↓
Quote acceptance store
~~~

# Scalability

Conditional single aggregate transition

# Determinism

Owner business time at acceptance cut

# Resource safety

No arbitrary extension of expiry

# Errors

Expired versus revision conflict

# Serialization

Quote version, buyer scope, timestamp

# Testing

**Proposed; NotRun.** Valid V1 USD40 after issuing V2 USD45 remains accepted at40
