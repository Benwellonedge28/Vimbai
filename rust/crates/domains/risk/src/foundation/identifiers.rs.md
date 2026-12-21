<!-- Stable scoped risk identities; planned design only, no implementation claimed. -->

# Ownership

This file owns stable scoped risk identities from RiskRef and source evidence identity.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Persist risk key independent of label and total count

# Integration

~~~text
Scoped RiskRef and source evidence identity
   ↓
Stable scoped risk identities
   ↓
Migration reviewer
~~~

# Scalability

Page scoped identifiers records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by migration reviewer.

# Errors

UnqualifiedEvidence keeps the original identifiers state unchanged.

# Serialization

Versioned scope, RiskRef and source evidence identity, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Swapped evidence cannot pass equal count comparison.
