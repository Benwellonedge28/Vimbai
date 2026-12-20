<!-- Origin evidence qualified by scope and generation; planned design only, no implementation claimed. -->

# Ownership

This file owns origin evidence qualified by scope and generation.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not infer origin identity from address text alone.

# Integration

~~~text
Qualified logistics evidence for origin
   ↓
Origin evidence qualified by scope and generation
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped origin references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing origin and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing origin evidence.

# Errors

MissingOriginEvidence, ScopeMismatch.

# Serialization

Encode origin evidence qualified by scope and generation with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Same address but different custodian causes conflict.
