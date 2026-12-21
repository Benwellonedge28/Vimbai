<!-- Maintain programme identity separate from participant totals; planned design only, no implementation claimed. -->

# Ownership

This file owns maintain programme identity separate from participant totals for ProgrammeId, reportable aggregate and viewer grant.

# Does not own

This file does not own title or rights enactment, funds movement, access grants, Accounting or Ledger posting.

# Invariants

Registered count does not prove delivery

# Integration

~~~text
Scoped ProgrammeId, reportable aggregate and viewer grant
   ↓
Maintain programme identity separate from participant totals
   ↓
Authorized programme registry review
~~~

# Scalability

Page indexed programme registry by immutable evidence cutoff with explicit resource budgets.

# Determinism

Use exact stable identifiers and recorded source versions; preserve prior-edition status.

# Resource safety

Check recipient scope before dereferencing owner data; do not expose foreign records.

# Errors

EvidenceMissing or ScopeMismatch preserves previous programme registry and historical proof.

# Serialization

Versioned scope, ProgrammeId, reportable aggregate and viewer grant, observation provenance and explicit qualification state.

# Testing

**Proposed; NotRun.** 100 planned70 registered50 served.
