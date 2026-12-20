<!-- Use exact contract terms for default assessment inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns use exact contract terms for default assessment inputs for InstrumentTermsCut, due history and evidence state.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Monthly template cannot override irregular maturity

# Integration

~~~text
Scoped InstrumentTermsCut, due history and evidence state
   ↓
Use exact contract terms for default assessment inputs
   ↓
Authorized default inputs review
~~~

# Scalability

Page scoped default inputs under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous default inputs unchanged.

# Serialization

Versioned scope, InstrumentTermsCut, due history and evidence state, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD250 date stays explicit under qualification.
