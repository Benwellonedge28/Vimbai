<!-- Unresolved competing requirement editions; planned design only, no implementation claimed. -->

# Ownership

This file owns detecting conflicting eligible requirements without selecting an unsupported winner.

# Does not own

This file does not own implementing law or creating approval.

# Invariants

Keep competing versioned requirements distinct; unresolved effective applicability blocks a qualified finding.

# Integration

~~~text
Eligible framework conditions and approved sources
   ↓
Unresolved competing requirement editions
   ↓
Review queue
~~~

# Scalability

Page exact conflicting requirements.

# Determinism

Pin dates and edition; stable ordering explains, not decides.

# Resource safety

Hold affected findings without mutating historical cases.

# Errors

Conflict and MissingEvidence differ.

# Serialization

Persist independent requirement refs and qualification status.

# Testing

**Proposed; NotRun.** Two edition candidates with missing scope evidence neither qualify as a finding.
