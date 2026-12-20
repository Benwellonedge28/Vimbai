<!-- Request scope and signed variance; planned design only, no implementation claimed. -->

# Ownership

This file owns request scope and signed variance.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Never apply by resetting current to observed count.

# Integration

~~~text
Qualified inventory evidence for adjustment request
   ↓
Request scope and signed variance
   ↓
Scoped counting reader
~~~

# Scalability

Read the scoped adjustment request references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing adjustment request and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing adjustment request evidence.

# Errors

MissingAdjustmentRequestEvidence, ScopeMismatch.

# Serialization

Encode request scope and signed variance with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** At live13 apply approved minus two to reach11.
