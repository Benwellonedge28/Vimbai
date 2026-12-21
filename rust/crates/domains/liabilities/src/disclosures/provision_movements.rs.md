<!-- Separate model output and recognized action; planned design only, no implementation claimed. -->

# Ownership

This file owns separate model output and recognized action for ModelRevision, calculation result and owner evidence.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Deprecated default probability cannot establish recognized liability

# Integration

~~~text
Scoped ModelRevision, calculation result and owner evidence
   ↓
Separate model output and recognized action
   ↓
Authorized provision movements review
~~~

# Scalability

Page scoped provision movements under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous provision movements unchanged.

# Serialization

Versioned scope, ModelRevision, calculation result and owner evidence, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD80 estimate unresolved absent explicit evidence.
