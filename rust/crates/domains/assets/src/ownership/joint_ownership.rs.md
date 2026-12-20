<!-- Identify documented holders separately; planned design only, no implementation claimed. -->

# Ownership

This file owns identify documented holders separately for JointInterestRefs and exact source scope.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not infer equal fractions from joint label

# Integration

~~~text
Scoped JointInterestRefs and exact source scope
   ↓
Identify documented holders separately
   ↓
Authorized joint ownership review
~~~

# Scalability

Page scoped joint ownership under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous joint ownership unchanged.

# Serialization

Versioned scope, JointInterestRefs and exact source scope, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Two holdings remain separate despite shared serial.
