<!-- Conserve approved and observed amounts; planned design only, no implementation claimed. -->

# Ownership

This file owns conserve approved and observed amounts for DecisionCut and exact receipt evidence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not count duplicate observed receipt

# Integration

~~~text
Scoped DecisionCut and exact receipt evidence
   ↓
Conserve approved and observed amounts
   ↓
Authorized invariants review
~~~

# Scalability

Page indexed invariants records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior invariants status and immutable history.

# Serialization

Versioned scope, DecisionCut and exact receipt evidence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Expected 80, 30 observed, remainder50 across replay.
