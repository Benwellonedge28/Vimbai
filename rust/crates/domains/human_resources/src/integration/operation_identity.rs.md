<!-- Cross-domain correction correlation; planned design only, no implementation claimed. -->

# Ownership

This file owns retain original HR owner operation key for evidence lookup.

# Does not own

This file does not own retrying mutations in other domains.

# Invariants

Lost approval reply reuses original operation; a new ID does not recover uncertain outcome.

# Integration

~~~text
Scoped original operation and receipt status
   ↓
Cross-domain correction correlation
   ↓
HR integration recovery
~~~

# Scalability

Index outstanding source operations.

# Determinism

Use canonical digest independent of transport retry count.

# Resource safety

No reissue when authority uncertain.

# Errors

IntentConflict, OutcomeUnknown.

# Serialization

Retain exact operation and minimum scope.

# Testing

**Proposed; NotRun.** One accepted correction after two receipt reads.
