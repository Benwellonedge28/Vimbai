<!-- Represent partial decisions; planned design only, no implementation claimed. -->

# Ownership

This file owns represent partial decisions from ClaimId, Approved80 and Requested100.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Keep approved USD80 separate from submitted USD100 and received zero

# Integration

~~~text
Scoped ClaimId, Approved80 and Requested100
   ↓
Represent partial decisions
   ↓
Claim status view
~~~

# Scalability

Page scoped partial approval records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by claim status view.

# Errors

UnqualifiedEvidence keeps the original partial approval state unchanged.

# Serialization

Versioned scope, ClaimId, Approved80 and Requested100, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** Partial approval never makes confirmed cash positive.
