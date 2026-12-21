<!-- Preserve distinction between old and restated views; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve distinction between old and restated views for OriginalCut, CorrectionRef and new edition.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Equal totals do not bypass source lineage check

# Integration

~~~text
Scoped OriginalCut, CorrectionRef and new edition
   ↓
Preserve distinction between old and restated views
   ↓
Authorized restatement review
~~~

# Scalability

Page scoped restatement under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous restatement unchanged.

# Serialization

Versioned scope, OriginalCut, CorrectionRef and new edition, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** New cut with swapped identities blocked.
