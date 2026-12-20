<!-- Register scheme independently; planned design only, no implementation claimed. -->

# Ownership

This file owns register scheme independently from SchemeRef and RegistryEvidence.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Scheme creation does not certify received transfer or acceptance

# Integration

~~~text
Scoped SchemeRef and RegistryEvidence
   ↓
Register scheme independently
   ↓
Administration
~~~

# Scalability

Page scoped registration records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by administration.

# Errors

UnqualifiedEvidence keeps the original registration state unchanged.

# Serialization

Versioned scope, SchemeRef and RegistryEvidence, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Receiving scheme exists while USD500 transfer remains pending.
