<!-- Debt concentration by qualified lender; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped concentration shares.

# Does not own

This file does not own External transfers, source rewrites, or authorizing owner effects.

# Invariants

An equal display lender cannot link a different Book; zero eligible denominator remains undefined.

# Integration

~~~text
Lender identity and covered obligations
   ↓
Debt concentration by qualified lender
   ↓
Authorized scoped review projection
~~~

# Scalability

Page only the covered source population.

# Determinism

Pin original source revisions, effective cut and native units.

# Resource safety

No mutation from an incomplete observation or advisory projection.

# Errors

ScopeMismatch, EvidenceIncomplete.

# Serialization

Carry stable underlying references, effective cut and typed outcome.

# Testing

**Proposed; NotRun.** **NotRun.** An approved reference for Book A cannot be reused for Book B even with equal display institution. A lender reference is not an approval or funding receipt.
