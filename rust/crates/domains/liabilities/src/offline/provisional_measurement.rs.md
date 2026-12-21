<!-- Keep disconnected measurements non-authoritative; planned design only, no implementation claimed. -->

# Ownership

This file owns keep disconnected measurements non-authoritative for CachedEvidenceCut and local provisional outcome.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Cached owner approvals cannot post or settle

# Integration

~~~text
Scoped CachedEvidenceCut and local provisional outcome
   ↓
Keep disconnected measurements non-authoritative
   ↓
Authorized provisional measurement review
~~~

# Scalability

Page scoped provisional measurement under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous provisional measurement unchanged.

# Serialization

Versioned scope, CachedEvidenceCut and local provisional outcome, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Revoked grant retains provisional records only.
