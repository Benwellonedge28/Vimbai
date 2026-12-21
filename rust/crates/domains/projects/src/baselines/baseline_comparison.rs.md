<!-- Compare stale change to proper basis; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify comparison against explicitly named baselines.

# Does not own

This file does not own silently rebaselining.

# Invariants

Approved change for A becomes conflict when independent B activates; preserve comparison refs and requalify.

# Integration

~~~text
Approved A, current B and change intent
   ↓
Compare stale change to proper basis
   ↓
Change review
~~~

# Scalability

Page scoped differences by stable key.

# Determinism

Keep prior and current editions distinct.

# Resource safety

No fallback or alteration of B.

# Errors

BaselineConflict.

# Serialization

Store comparison basis and typed unresolved outcome.

# Testing

**Proposed; NotRun.** Approve A then activate B; stale change cannot apply.
