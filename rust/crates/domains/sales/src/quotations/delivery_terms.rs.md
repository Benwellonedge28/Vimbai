<!-- Sales contract: delivery terms; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain offered expectations.

# Does not own

This file does not own Delivery occurrence, title or acceptance.

# Invariants

A promised date never proves goods delivered

# Integration

~~~text
Issued quote and qualified terms revision
   ↓
Sales contract: delivery terms
   ↓
Order conversion
~~~

# Scalability

Page milestone refs

# Determinism

Retain effective date independently of observation

# Resource safety

Do not expose restricted addresses in summaries

# Errors

Missing term remains absent

# Serialization

Expected date, term version and location key

# Testing

**Proposed; NotRun.** Order ten, dispatch eight, delivered seven keeps promised ten intact
