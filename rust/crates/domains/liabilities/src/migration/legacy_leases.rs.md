<!-- Preserve prior lease carrying basis and source; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve prior lease carrying basis and source for LegacyLeaseRef, carrying basis and target mapping evidence.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Never replace old estimate by approved portion automatically

# Integration

~~~text
Scoped LegacyLeaseRef, carrying basis and target mapping evidence
   ↓
Preserve prior lease carrying basis and source
   ↓
Authorized legacy leases review
~~~

# Scalability

Page scoped legacy leases under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous legacy leases unchanged.

# Serialization

Versioned scope, LegacyLeaseRef, carrying basis and target mapping evidence, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** 1000 original and 700 candidate remain separate.
