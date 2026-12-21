<!-- Keep legacy payable and same obligation mapping separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep legacy payable and same obligation mapping separate for OriginalPayableId, accrued obligation source and supplier.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not duplicate billed and unbilled totals

# Integration

~~~text
Scoped OriginalPayableId, accrued obligation source and supplier
   ↓
Keep legacy payable and same obligation mapping separate
   ↓
Authorized legacy payables review
~~~

# Scalability

Page scoped legacy payables under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous legacy payables unchanged.

# Serialization

Versioned scope, OriginalPayableId, accrued obligation source and supplier, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD80 invoice maps precisely or stays unmatched.
