<!-- Fence risk edits at authoritative cut; planned design only, no implementation claimed. -->

# Ownership

This file owns fence risk edits at authoritative cut from Revision and operation digest.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Use immutable versioning and same original op on unknown outcome

# Integration

~~~text
Scoped Revision and operation digest
   ↓
Fence risk edits at authoritative cut
   ↓
Risk register
~~~

# Scalability

Page scoped risk revision records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by risk register.

# Errors

UnqualifiedEvidence keeps the original risk revision state unchanged.

# Serialization

Versioned scope, Revision and operation digest, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Lost response can resolve one committed revision only.
