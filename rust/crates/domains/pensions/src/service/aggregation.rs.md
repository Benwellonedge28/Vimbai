<!-- Coordinate credited service totals; planned design only, no implementation claimed. -->

# Ownership

This file owns coordinate credited service totals from ProgrammeRefs and coordination rule revision.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Keep cross-programme overlap separate until policy gives allocation

# Integration

~~~text
Scoped ProgrammeRefs and coordination rule revision
   ↓
Coordinate credited service totals
   ↓
Benefit assessment
~~~

# Scalability

Page scoped aggregation records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by benefit assessment.

# Errors

UnqualifiedEvidence keeps the original aggregation state unchanged.

# Serialization

Versioned scope, ProgrammeRefs and coordination rule revision, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Two six-month intervals alone cannot prove twelve months.
