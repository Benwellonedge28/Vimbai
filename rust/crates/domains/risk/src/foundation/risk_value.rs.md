<!-- Represent denominated exposure; planned design only, no implementation claimed. -->

# Ownership

This file owns represent denominated exposure from ExactMoney and source cut.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Do not collapse unlike currencies absent explicitly qualified basis

# Integration

~~~text
Scoped ExactMoney and source cut
   ↓
Represent denominated exposure
   ↓
Risk report
~~~

# Scalability

Page scoped risk value records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by risk report.

# Errors

UnqualifiedEvidence keeps the original risk value state unchanged.

# Serialization

Versioned scope, ExactMoney and source cut, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** USD100 and EUR100 retain separate denominators.
