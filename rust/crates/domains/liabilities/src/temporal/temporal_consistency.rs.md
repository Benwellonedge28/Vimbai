<!-- Reject mixed term and evidence versions; planned design only, no implementation claimed. -->

# Ownership

This file owns reject mixed term and evidence versions for ScheduleCut, TermRevision and basis cut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No combining unlike currencies or dates silently

# Integration

~~~text
Scoped ScheduleCut, TermRevision and basis cut
   ↓
Reject mixed term and evidence versions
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

Versioned scope, ScheduleCut, TermRevision and basis cut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Irregular terms repeated at same cut keep exact values.
