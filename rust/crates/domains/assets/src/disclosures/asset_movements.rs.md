<!-- Report movement facts without assigning title; planned design only, no implementation claimed. -->

# Ownership

This file owns report movement facts without assigning title for MovementCut and matching source receipts.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not infer event completeness from same totals

# Integration

~~~text
Scoped MovementCut and matching source receipts
   ↓
Report movement facts without assigning title
   ↓
Authorized asset movements review
~~~

# Scalability

Page scoped asset movements under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous asset movements unchanged.

# Serialization

Versioned scope, MovementCut and matching source receipts, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Swapped components fail disclosure lineage.
