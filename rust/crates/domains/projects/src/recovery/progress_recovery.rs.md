<!-- Recovered progress source coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile recovered progress evidence against exact identities.

# Does not own

This file does not own accepting reported work.

# Invariants

Replacement source with same count and total blocks promotion; 9 observed and 7 accepted retain separate roles.

# Integration

~~~text
Staged progress and original proof refs
   ↓
Recovered progress source coverage
   ↓
Progress recovery
~~~

# Scalability

Batch source-key checks.

# Determinism

Pin source versions and cut.

# Resource safety

No count equality qualification.

# Errors

SourceIdentityMismatch.

# Serialization

Retain original and recovered scope IDs.

# Testing

**Proposed; NotRun.** Swap one evidence ID at same total and block.
