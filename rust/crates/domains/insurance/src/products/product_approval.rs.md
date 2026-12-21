<!-- Qualify product approval; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify product approval from ApprovalRef and ProductDigest.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Approve only stated product edition, not coverage or binding

# Integration

~~~text
Scoped ApprovalRef and ProductDigest
   ↓
Qualify product approval
   ↓
Product catalogue
~~~

# Scalability

Page scoped product approval records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by product catalogue.

# Errors

UnqualifiedEvidence keeps the original product approval state unchanged.

# Serialization

Versioned scope, ApprovalRef and ProductDigest, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Approved definition alone never certifies quoted coverage.
