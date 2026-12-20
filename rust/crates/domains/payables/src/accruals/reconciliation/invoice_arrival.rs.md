<!-- Supplier invoice arrival resolves accrued source obligation; planned design only, no implementation claimed. -->

# Ownership

This file owns exact invoice-to-accrual evidence handoff.

# Does not own

This file does not own deciding recognition or reversing/posting directly.

# Invariants

Correlate exact supplier/line and original obligation before replacement/reversal. Equal amounts alone never qualify and unresolved pair cannot be finalized as two independent obligations from same source.

# Integration

~~~text
Qualified line and accrual evidence
   ↓
Supplier invoice arrival resolves accrued source obligation
   ↓
Accounting and Payables review
~~~

# Scalability

Lookup scoped original obligation; page candidate links with coverage.

# Determinism

Pin both editions and exact matching basis.

# Resource safety

Preserve all source history and keep ambiguity pending.

# Errors

NoSourceLink, AmbiguousMatch, ScopeConflict.

# Serialization

Invoice/accrual and origin IDs and exact qualified/residual amounts.

# Testing

**Proposed; NotRun.** Same-source USD100 accrual and USD100 invoice do not mean USD200 obligation; unrelated equal amount remains unmatched.
