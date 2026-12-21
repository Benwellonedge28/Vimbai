<!-- Verify source authority; planned design only, no implementation claimed. -->

# Ownership

This file owns verify source authority from EmploymentEvidenceRef and ProgrammeGrant.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Verification covers only sourced interval and named programme

# Integration

~~~text
Scoped EmploymentEvidenceRef and ProgrammeGrant
   ↓
Verify source authority
   ↓
Qualification reviewer
~~~

# Scalability

Page scoped verification records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by qualification reviewer.

# Errors

UnqualifiedEvidence keeps the original verification state unchanged.

# Serialization

Versioned scope, EmploymentEvidenceRef and ProgrammeGrant, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Two independent source authorities do not automatically coordinate credits.
