<!-- Refuse qualification on missing observations; planned design only, no implementation claimed. -->

# Ownership

This file owns refuse qualification on missing observations from Scoped assessment facts and required evidence checklist version.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Missing survey coverage blocks positive assurance, not historic reading

# Integration

~~~text
Scoped Scoped assessment facts and required evidence checklist version
   ↓
Refuse qualification on missing observations
   ↓
Limit gate
~~~

# Scalability

Page scoped limit precondition records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by limit gate.

# Errors

UnqualifiedEvidence keeps the original limit precondition state unchanged.

# Serialization

Versioned scope, Scoped assessment facts and required evidence checklist version, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Unanswered survey items cannot establish compliance.
