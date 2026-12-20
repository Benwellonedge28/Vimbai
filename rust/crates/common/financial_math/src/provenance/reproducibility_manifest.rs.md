<!-- Financial calculation replay manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns binding an exact request to its numerical method, policy editions and legacy adapter identity.

# Does not own

This file does not own rewriting old Treasury behavior or storing market data.

# Invariants

Replay resolves immutable editions; a Treasury legacy monthly result stays identified as legacy even when numbers match a generalized schedule.

# Integration

~~~text
Financial request and result evidence
   ↓
Financial calculation replay manifest
   ↓
Replay and compatibility checks
~~~

# Scalability

Stream referenced inputs; do not require the entire reference dataset in memory.

# Determinism

Freeze inputs and stable ordering, not wall-clock defaults.

# Resource safety

Fail closed on unresolved versions; retain earlier replay records.

# Errors

Distinguish VersionUnavailable, InputDrift and NotRun.

# Serialization

Persist exact value representation and the complete referenced edition set.

# Testing

**Proposed; NotRun.** Round-trip an explicit zero and an undefined result; replay a qualified schedule after changing the ambient calendar edition and obtain the original result.
