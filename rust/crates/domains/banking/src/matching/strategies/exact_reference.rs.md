<!-- Compare original scoped references; planned design only, no implementation claimed. -->

# Ownership

This file owns Typed reference evidence.

# Does not own

This file does not own Allocating settlement.

# Invariants

Matching reference strengthens candidate but cannot distinguish two same-ID-looking observations.

# Integration

~~~text
Normalized provider row
   ↓
Compare original scoped references
   ↓
Candidate evaluator
~~~

# Scalability

Index qualified reference.

# Determinism

Pin original normalization.

# Resource safety

No identity by text.

# Errors

NonUniqueReference.

# Serialization

Raw and normalized references.

# Testing

**Proposed; NotRun.** Two USD30 same ref remain unresolved.
