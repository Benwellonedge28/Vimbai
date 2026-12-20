<!-- Qualify an allocation proposal without execution; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify an allocation proposal without execution for SettlementEdition, authorized evidence and intended split.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No amounts applied until external receipt matches

# Integration

~~~text
Scoped SettlementEdition, authorized evidence and intended split
   ↓
Qualify an allocation proposal without execution
   ↓
Authorized settlement policy review
~~~

# Scalability

Page scoped settlement policy under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous settlement policy unchanged.

# Serialization

Versioned scope, SettlementEdition, authorized evidence and intended split, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD240 observed before decision remains unapplied.
