<!-- Require assigned owner resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns require assigned owner resolution for OccurrenceId, conflicting source refs and reviewer authority.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Same numerical threshold does not resolve contradictory facts

# Integration

~~~text
Scoped OccurrenceId, conflicting source refs and reviewer authority
   ↓
Require assigned owner resolution
   ↓
Authorized incident verification review
~~~

# Scalability

Use indexed scoped incident verification reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior incident verification and history.

# Serialization

Versioned scope, OccurrenceId, conflicting source refs and reviewer authority, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Both source reports remain until authoritative decision.
