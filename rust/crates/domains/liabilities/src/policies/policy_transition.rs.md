<!-- Track superseding policy and historical exposure separately; planned design only, no implementation claimed. -->

# Ownership

This file owns track superseding policy and historical exposure separately for PriorEdition, successor and source approval.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not alter issued report on later live policy

# Integration

~~~text
Scoped PriorEdition, successor and source approval
   ↓
Track superseding policy and historical exposure separately
   ↓
Authorized policy transition review
~~~

# Scalability

Page scoped policy transition under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous policy transition unchanged.

# Serialization

Versioned scope, PriorEdition, successor and source approval, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Rev5 refusal leaves rev4 draft preserved.
