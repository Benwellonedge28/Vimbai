<!-- Pin effective dates independently of observed dates; planned design only, no implementation claimed. -->

# Ownership

This file owns pin effective dates independently of observed dates for EventRef, asserted effective date and owner cutoff.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Backdated correction does not rewrite earlier issue

# Integration

~~~text
Scoped EventRef, asserted effective date and owner cutoff
   ↓
Pin effective dates independently of observed dates
   ↓
Authorized effective dates review
~~~

# Scalability

Page scoped effective dates under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous effective dates unchanged.

# Serialization

Versioned scope, EventRef, asserted effective date and owner cutoff, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Late accepted correction creates a restated view only.
