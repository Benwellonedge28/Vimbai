<!-- Append service correction; planned design only, no implementation claimed. -->

# Ownership

This file owns append service correction from OperationId and expected service revision.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Amend prospectively in recorded sequence and preserve old interval evidence

# Integration

~~~text
Scoped OperationId and expected service revision
   ↓
Append service correction
   ↓
Service register
~~~

# Scalability

Page scoped service adjustment records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by service register.

# Errors

UnqualifiedEvidence keeps the original service adjustment state unchanged.

# Serialization

Versioned scope, OperationId and expected service revision, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Original cutoff stays readable after overlap correction.
