<!-- Present open balance by component; planned design only, no implementation claimed. -->

# Ownership

This file owns present open balance by component for DebtCut, principal and charges evidence.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No zero outstanding from partial receipt

# Integration

~~~text
Scoped DebtCut, principal and charges evidence
   ↓
Present open balance by component
   ↓
Authorized outstanding query review
~~~

# Scalability

Page scoped outstanding query under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous outstanding query unchanged.

# Serialization

Versioned scope, DebtCut, principal and charges evidence, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Remaining 800 principal and 30 charges separately.
