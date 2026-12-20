<!-- Append decision successor without deleting history; planned design only, no implementation claimed. -->

# Ownership

This file owns append decision successor without deleting history for NewDecisionRef, previous revision and scoped evidence.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Replay does not create second decision

# Integration

~~~text
Scoped NewDecisionRef, previous revision and scoped evidence
   ↓
Append decision successor without deleting history
   ↓
Authorized revised decision review
~~~

# Scalability

Index scoped revised decision at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original revised decision state unchanged.

# Serialization

Versioned scope, NewDecisionRef, previous revision and scoped evidence, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Original result and revised edition both remain reproducible.
