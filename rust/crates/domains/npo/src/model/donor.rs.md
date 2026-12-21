<!-- Use minimal donor evidence references; planned design only, no implementation claimed. -->

# Ownership

This file owns use minimal donor evidence references for DonorRef, relationship revision and report scope.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Public aggregate approval cannot infer donor receipt or acceptance

# Integration

~~~text
Scoped DonorRef, relationship revision and report scope
   ↓
Use minimal donor evidence references
   ↓
Authorized donor view
~~~

# Scalability

Index scoped donor and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior donor unchanged.

# Serialization

Versioned scope, DonorRef, relationship revision and report scope, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Approved report has no inferred donor delivery receipt.
