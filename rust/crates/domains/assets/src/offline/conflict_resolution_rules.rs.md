<!-- Preserve conflicting asset candidates for review; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve conflicting asset candidates for review for Candidate A/B and original authoritative component refs.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not merge based on equal totals

# Integration

~~~text
Scoped Candidate A/B and original authoritative component refs
   ↓
Preserve conflicting asset candidates for review
   ↓
Authorized conflict resolution rules review
~~~

# Scalability

Page scoped conflict resolution rules under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous conflict resolution rules unchanged.

# Serialization

Versioned scope, Candidate A/B and original authoritative component refs, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Swap of equal-valued component IDs remains unresolved.
