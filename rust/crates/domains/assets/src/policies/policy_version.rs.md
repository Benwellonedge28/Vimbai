<!-- Keep policy versions at original provisional state; planned design only, no implementation claimed. -->

# Ownership

This file owns keep policy versions at original provisional state for PreviousPolicyRef, successor and recorded cut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

New edition never rewrites older component links

# Integration

~~~text
Scoped PreviousPolicyRef, successor and recorded cut
   ↓
Keep policy versions at original provisional state
   ↓
Authorized policy version review
~~~

# Scalability

Page scoped policy version under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous policy version unchanged.

# Serialization

Versioned scope, PreviousPolicyRef, successor and recorded cut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Equal amount migration with swapped identities blocked.
