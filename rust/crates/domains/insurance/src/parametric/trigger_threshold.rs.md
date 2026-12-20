<!-- Preserve conflicting indicator observations; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve conflicting indicator observations from ThresholdRevision and scoped observation set.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Conflicting eligible facts stay unresolved until designated decision

# Integration

~~~text
Scoped ThresholdRevision and scoped observation set
   ↓
Preserve conflicting indicator observations
   ↓
Evidence reviewer
~~~

# Scalability

Page scoped trigger threshold records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by evidence reviewer.

# Errors

UnqualifiedEvidence keeps the original trigger threshold state unchanged.

# Serialization

Versioned scope, ThresholdRevision and scoped observation set, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Observations on opposite sides do not create payable.
