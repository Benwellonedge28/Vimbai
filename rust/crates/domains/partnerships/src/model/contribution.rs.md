<!-- Separate capital and loan observations; planned design only, no implementation claimed. -->

# Ownership

This file owns separate capital and loan observations for CommitmentRef, qualified capital receipt and LoanRef.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Partner loan never increases classified capital contribution

# Integration

~~~text
Scoped CommitmentRef, qualified capital receipt and LoanRef
   ↓
Separate capital and loan observations
   ↓
Authorized contribution view
~~~

# Scalability

Index scoped contribution and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior contribution unchanged.

# Serialization

Versioned scope, CommitmentRef, qualified capital receipt and LoanRef, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** USD100 committed, USD60 confirmed, USD40 open; USD20 loan separate.
