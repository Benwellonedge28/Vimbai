<!-- Resolve maintenance policy; planned design only, no implementation claimed. -->

# Ownership

This file owns Select eligible edition from scope and effective time.

# Does not own

This file does not own Grant issuance or physical work.

# Invariants

No newest-by-default use on approved historical plan

# Integration

~~~text
Policy register and approved plan
   ↓
Resolve maintenance policy
   ↓
Work applicability review
~~~

# Scalability

Cache immutable revisions only

# Determinism

Explicit version selection using owner cut

# Resource safety

Refuse expired snapshot instead of fallback

# Errors

Ambiguous or expired distinct

# Serialization

Scope, version and selection cutoff

# Testing

**Proposed; NotRun.** Existing plan points to retired edition with separate suitability check
