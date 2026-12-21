<!-- Bind owner policy reference to acquisition fact; planned design only, no implementation claimed. -->

# Ownership

This file owns bind owner policy reference to acquisition fact for PolicyId, revision and source ScopeId.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Policy read does not assert Accounting outcome

# Integration

~~~text
Scoped PolicyId, revision and source ScopeId
   ↓
Bind owner policy reference to acquisition fact
   ↓
Authorized policy reference review
~~~

# Scalability

Page scoped policy reference under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous policy reference unchanged.

# Serialization

Versioned scope, PolicyId, revision and source ScopeId, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Accepted asset with journal text remains unposted.
