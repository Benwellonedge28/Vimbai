<!-- Catalogue contract: catalogue configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns Store visibility and projection configuration.

# Does not own

This file does not own Stock availability or grants.

# Invariants

Configuration cannot advertise cached stock as fresh proof

# Integration

~~~text
Authorized catalogue configuration
   ↓
Catalogue contract: catalogue configuration
   ↓
Marketplace listing view
~~~

# Scalability

Bound policy loading per snapshot

# Determinism

Explicit revision and effective time

# Resource safety

Removal of visibility rule rechecks current access

# Errors

Unsupported setting blocks new publication

# Serialization

Config revision and capability flags

# Testing

**Proposed; NotRun.** Configured active listing with stale stock reports unknown
