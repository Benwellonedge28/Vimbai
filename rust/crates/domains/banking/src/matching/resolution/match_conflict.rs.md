<!-- Keep original confirmation on changed intent; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed conflict.

# Does not own

This file does not own Editing durable source.

# Invariants

Equal original identity with different facts is a conflict, not a new or equivalent attempt.

# Integration

~~~text
Prior result and attempted digest
   ↓
Keep original confirmation on changed intent
   ↓
Review
~~~

# Scalability

Page attempts.

# Determinism

Pin original request.

# Resource safety

No overwrite.

# Errors

DigestConflict.

# Serialization

Original and contender digests.

# Testing

**Proposed; NotRun.** Changed payload preserves row count.
