<!-- Fetch approved irregular instrument terms; planned design only, no implementation claimed. -->

# Ownership

This file owns fetch approved irregular instrument terms for Versioned InstrumentRef and dated terms cut.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No synthesizing monthly due dates when evidence incomplete

# Integration

~~~text
Scoped Versioned InstrumentRef and dated terms cut
   ↓
Fetch approved irregular instrument terms
   ↓
Authorized instrument provider review
~~~

# Scalability

Page scoped instrument provider under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous instrument provider unchanged.

# Serialization

Versioned scope, Versioned InstrumentRef and dated terms cut, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD150/250/600 exact and ordered at approved dates.
