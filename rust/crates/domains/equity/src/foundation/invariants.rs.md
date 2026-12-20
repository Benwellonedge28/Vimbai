<!-- Assert register evidence conservation; planned design only, no implementation claimed. -->

# Ownership

This file owns assert register evidence conservation for PositionSet, holder references and exact units.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Unit equality is necessary but cannot replace scoped identity evidence

# Integration

~~~text
Scoped PositionSet, holder references and exact units
   ↓
Assert register evidence conservation
   ↓
Authorized invariants review
~~~

# Scalability

Index scoped invariants at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior invariants unchanged.

# Serialization

Versioned scope, PositionSet, holder references and exact units, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Swapped holders fail invariant despite same unit total.
