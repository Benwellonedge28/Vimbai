<!-- Keep each page on exact same source cut; planned design only, no implementation claimed. -->

# Ownership

This file owns keep each page on exact same source cut for ScopedCursor, snapshot edition and identity key.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Reject changed cursor scope and mixed-cut results

# Integration

~~~text
Scoped ScopedCursor, snapshot edition and identity key
   ↓
Keep each page on exact same source cut
   ↓
Authorized pagination review
~~~

# Scalability

Page scoped pagination under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous pagination unchanged.

# Serialization

Versioned scope, ScopedCursor, snapshot edition and identity key, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Equal totals but supplier swap cannot certify imported cursor page.
