<!-- Plan components revision coherence; planned design only, no implementation claimed. -->

# Ownership

This file owns verify candidate planning inputs at exact shared scope.

# Does not own

This file does not own releasing work.

# Invariants

Different cost-assumption and scope revisions prevent approved-plan replacement; complete candidate still awaits release.

# Integration

~~~text
Cost basis, work scope and prior plan
   ↓
Plan components revision coherence
   ↓
Plan acceptance review
~~~

# Scalability

Page component ref checks.

# Determinism

Pin input versions and intended plan version.

# Resource safety

No work release from validation alone.

# Errors

MixedInputRevision, ReleaseMissing.

# Serialization

Store coherent set and rejected inputs.

# Testing

**Proposed; NotRun.** Mix cost and scope; prior approved plan unchanged.
