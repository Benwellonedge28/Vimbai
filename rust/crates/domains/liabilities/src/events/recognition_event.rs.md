<!-- Require named Accounting outcome evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns require named accounting outcome evidence for RecognitionRef and current qualifying probability proof.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Legacy model output cannot create recognized liability by itself

# Integration

~~~text
Scoped RecognitionRef and current qualifying probability proof
   ↓
Require named Accounting outcome evidence
   ↓
Authorized recognition event review
~~~

# Scalability

Page scoped recognition event under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous recognition event unchanged.

# Serialization

Versioned scope, RecognitionRef and current qualifying probability proof, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD80 estimate with missing evidence stays unrecognized.
