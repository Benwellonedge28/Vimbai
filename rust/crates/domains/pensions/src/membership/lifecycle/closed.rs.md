<!-- Read closed membership without financial inference; planned design only, no implementation claimed. -->

# Ownership

This file owns read closed membership without financial inference for ClosedState, balance evidence and current cut.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Member closure cannot close outstanding payable automatically

# Integration

~~~text
Scoped ClosedState, balance evidence and current cut
   ↓
Read closed membership without financial inference
   ↓
Authorized closed review
~~~

# Scalability

Index scoped closed at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original closed state unchanged.

# Serialization

Versioned scope, ClosedState, balance evidence and current cut, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** USD20 open remains until qualified owner evidence.
