<!-- Separate approved policy and actual journal; planned design only, no implementation claimed. -->

# Ownership

This file owns separate approved policy and actual journal for DepreciationPolicyCut and method reference.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Approval cannot post depreciation

# Integration

~~~text
Scoped DepreciationPolicyCut and method reference
   ↓
Separate approved policy and actual journal
   ↓
Authorized depreciation policy review
~~~

# Scalability

Page scoped depreciation policy under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous depreciation policy unchanged.

# Serialization

Versioned scope, DepreciationPolicyCut and method reference, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Approved schedule reaches USD100 without retired state.
