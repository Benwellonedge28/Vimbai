<!-- Scope claim review inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns scope claim review inputs from ClaimId, bound policy version and submitted exact Amount.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Retain requested USD100 without deciding or settling it

# Integration

~~~text
Scoped ClaimId, bound policy version and submitted exact Amount
   ↓
Scope claim review inputs
   ↓
Claim reviewer
~~~

# Scalability

Page scoped adjudication request records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by claim reviewer.

# Errors

UnqualifiedEvidence keeps the original adjudication request state unchanged.

# Serialization

Versioned scope, ClaimId, bound policy version and submitted exact Amount, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Intake does not mark any amount paid.
