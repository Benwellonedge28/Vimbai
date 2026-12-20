<!-- Qualified exact scope review; planned design only, no implementation claimed. -->

# Ownership

This file owns verify new proposal approval and current view fields.

# Does not own

This file does not own broadcasting protected data or applying work.

# Invariants

R1 approval can't qualify R2 and nested unauthorized fields stay undisclosed.

# Integration

~~~text
Exact scope digest, live grant and proposal
   ↓
Qualified exact scope review
   ↓
Scope security guard
~~~

# Scalability

Page allowed proof groups before checks.

# Determinism

Pin original receipt to current revision.

# Resource safety

No private value in denial.

# Errors

ScopeRevisionMismatch, DisclosureDenied.

# Serialization

Retain typed failure and private proof ref.

# Testing

**Proposed; NotRun.** Rev A approval + rev B data refuses disclosure/effect.
