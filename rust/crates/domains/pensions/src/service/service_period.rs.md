<!-- Retain distinct service periods; planned design only, no implementation claimed. -->

# Ownership

This file owns retain distinct service periods from MemberId, effective interval and original fact.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Store periods as scoped facts independent of credited totals

# Integration

~~~text
Scoped MemberId, effective interval and original fact
   ↓
Retain distinct service periods
   ↓
Credited service review
~~~

# Scalability

Page scoped service period records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by credited service review.

# Errors

UnqualifiedEvidence keeps the original service period state unchanged.

# Serialization

Versioned scope, MemberId, effective interval and original fact, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Overlap remains two facts, no silent additive credit.
