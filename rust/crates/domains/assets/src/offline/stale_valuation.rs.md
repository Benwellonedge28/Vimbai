<!-- Require current applicable valuation basis for qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns require current applicable valuation basis for qualification for ValuationCut, age policy and scoped source.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Historical appraisal remains readable but stale cannot certify proceeds

# Integration

~~~text
Scoped ValuationCut, age policy and scoped source
   ↓
Require current applicable valuation basis for qualification
   ↓
Authorized stale valuation review
~~~

# Scalability

Page scoped stale valuation under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous stale valuation unchanged.

# Serialization

Versioned scope, ValuationCut, age policy and scoped source, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD300 stale quote stays separately unresolved.
