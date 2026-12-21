<!-- Confirm independent benefit observation; planned design only, no implementation claimed. -->

# Ownership

This file owns confirm independent benefit observation from BenefitId, approved60 and observed receipt40.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Separate confirmed receipt and approved entitlement; no payment execution

# Integration

~~~text
Scoped BenefitId, approved60 and observed receipt40
   ↓
Confirm independent benefit observation
   ↓
Benefit statements
~~~

# Scalability

Page scoped settlement confirmation records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by benefit statements.

# Errors

UnqualifiedEvidence keeps the original settlement confirmation state unchanged.

# Serialization

Versioned scope, BenefitId, approved60 and observed receipt40, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Remaining USD20 open after confirming USD40.
