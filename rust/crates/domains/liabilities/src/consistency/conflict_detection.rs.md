<!-- Detect evidence misbindings before active mapping changes; planned design only, no implementation claimed. -->

# Ownership

This file owns detect evidence misbindings before active mapping changes for Baseline lineage and candidate mappings.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Equal aggregate not enough to suppress identity conflict

# Integration

~~~text
Scoped Baseline lineage and candidate mappings
   ↓
Detect evidence misbindings before active mapping changes
   ↓
Authorized conflict detection review
~~~

# Scalability

Page scoped conflict detection under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous conflict detection unchanged.

# Serialization

Versioned scope, Baseline lineage and candidate mappings, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Swapped suppliers cause held cutover.
