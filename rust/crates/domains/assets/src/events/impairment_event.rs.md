<!-- Keep observation separate from authorized effect; planned design only, no implementation claimed. -->

# Ownership

This file owns keep observation separate from authorized effect for EventRef, approved assessment scope and posting status.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No book effect from mere filing of event

# Integration

~~~text
Scoped EventRef, approved assessment scope and posting status
   ↓
Keep observation separate from authorized effect
   ↓
Authorized impairment event review
~~~

# Scalability

Page scoped impairment event under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous impairment event unchanged.

# Serialization

Versioned scope, EventRef, approved assessment scope and posting status, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Evidence reference can be stored with financial status unresolved.
