<!-- Qualify compatible effective and recorded cuts; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify compatible effective and recorded cuts for RegisterCut and OwnerPostingCut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Known asset at one cut doesn't prove posting by another

# Integration

~~~text
Scoped RegisterCut and OwnerPostingCut
   ↓
Qualify compatible effective and recorded cuts
   ↓
Authorized temporal consistency review
~~~

# Scalability

Page scoped temporal consistency under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous temporal consistency unchanged.

# Serialization

Versioned scope, RegisterCut and OwnerPostingCut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Accepted asset remains with posting unconfirmed.
