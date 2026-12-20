<!-- Resolve exact versioned recognition criteria; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve exact versioned recognition criteria for ScopeRef, policy date and explicit evidence status.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Unsupported basis remains unresolved, not default true

# Integration

~~~text
Scoped ScopeRef, policy date and explicit evidence status
   ↓
Resolve exact versioned recognition criteria
   ↓
Authorized policy resolution review
~~~

# Scalability

Page scoped policy resolution under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous policy resolution unchanged.

# Serialization

Versioned scope, ScopeRef, policy date and explicit evidence status, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Legacy USD80 estimate may render while new admission blocked.
