<!-- Qualify comparable quantitative measures; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify comparable quantitative measures from MeasureUnit, source reports and optional conversion evidence.

# Does not own

This file does not own external adjudication, payroll, cash execution, or Ledger posting.

# Invariants

Incompatible exposures remain separately reported

# Integration

~~~text
Scoped MeasureUnit, source reports and optional conversion evidence
   ↓
Qualify comparable quantitative measures
   ↓
Exposure reviewer
~~~

# Scalability

Page scoped limit measure records against a fixed evidence cut; stop explicitly at request budgets.

# Determinism

Use canonical scoped identities and frozen evidence revisions; original cut is reproducible.

# Resource safety

Check tenant and Book before reading dependent records; expose only evidence needed by exposure reviewer.

# Errors

UnqualifiedEvidence keeps the original limit measure state unchanged.

# Serialization

Versioned scope, MeasureUnit, source reports and optional conversion evidence, evidence cut, and outcome status; preserve explicit absent and unknown.

# Testing

**Proposed; NotRun.** USD100 and EUR100 cannot be added without basis.
