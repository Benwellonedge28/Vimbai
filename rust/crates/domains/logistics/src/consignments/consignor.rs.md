<!-- Scope and original sender identity link; planned design only, no implementation claimed. -->

# Ownership

This file owns scope and original sender identity link.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

A caller label cannot substitute for scoped sender evidence.

# Integration

~~~text
Qualified logistics evidence for consignor
   ↓
Scope and original sender identity link
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped consignor references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing consignor and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing consignor evidence.

# Errors

MissingConsignorEvidence, ScopeMismatch.

# Serialization

Encode scope and original sender identity link with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** One authorized request remains independent from possible carrier pickup.
