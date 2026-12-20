<!-- Policyholder lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns policyholder lineage from PartyRef and source revision.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Bind only the named policyholder and retain issuer identity

# Integration

~~~text
Scoped PartyRef and source revision
   ↓
Policyholder lineage
   ↓
Policy records
~~~

# Scalability

Page scoped policyholder reference records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by policy records.

# Errors

UnqualifiedEvidence keeps the original policyholder reference state unchanged.

# Serialization

Versioned scope, PartyRef and source revision, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Identical names do not resolve different parties as one.
