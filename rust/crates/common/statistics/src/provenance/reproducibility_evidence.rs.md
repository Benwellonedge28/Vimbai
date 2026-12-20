<!-- Scoped statistical replay qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns checking reproduction evidence against original exact inputs and compatibility edition.

# Does not own

This file does not own rewriting legacy call shapes or inferring source equality from totals.

# Invariants

Equal counts and sum do not prove equivalence if source identity or Book differs. Preserve legacy and qualified result state individually.

# Integration

~~~text
Qualified run record and current authorized replay request
   ↓
Scoped statistical replay qualification
   ↓
Numerical verification reader
~~~

# Scalability

Page manifests and scoped evidence checks under verification budget.

# Determinism

Freeze method edition, sample identity and accepted tolerance policy.

# Resource safety

Avoid exposing unauthorized observation identifiers or values.

# Errors

ScopeDrift, SourceMissing and ReplayMismatch differ.

# Serialization

Store source and method refs, exactness/tolerance status and historical run ID.

# Testing

**Proposed; NotRun.** Swap same-valued observation into another Book; reject parity even when count and sum match.
