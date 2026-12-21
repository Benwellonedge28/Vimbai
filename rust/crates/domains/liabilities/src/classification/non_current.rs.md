<!-- Retain long-dated term classification; planned design only, no implementation claimed. -->

# Ownership

This file owns retain long-dated term classification for ContractualDueRefs, authorized period policy and cut.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

No overdue or posting inference from projection

# Integration

~~~text
Scoped ContractualDueRefs, authorized period policy and cut
   ↓
Retain long-dated term classification
   ↓
Authorized non current view
~~~

# Scalability

Index scoped non current and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous non current unchanged.

# Serialization

Versioned scope, ContractualDueRefs, authorized period policy and cut, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Only installments outside eligible near-term cut retain candidate classification.
