<!-- Project committed received and outstanding amounts separately; planned design only, no implementation claimed. -->

# Ownership

This file owns project committed received and outstanding amounts separately for ContributionCut, exact commitment and receipt evidence.

# Does not own

This file does not own payment execution, Ledger posting, or identity grants.

# Invariants

Do not classify partner loan as capital or complete partial amount

# Integration

~~~text
Scoped ContributionCut, exact commitment and receipt evidence
   ↓
Project committed received and outstanding amounts separately
   ↓
Authorized contribution status view
~~~

# Scalability

Index scoped contribution status and page against a frozen cut without fixed semantic count limits.

# Determinism

Freeze evidence edition and original identity, never order by display labels.

# Resource safety

Check Book and principal before following sources; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict leaves prior contribution status unchanged.

# Serialization

Versioned scope, ContributionCut, exact commitment and receipt evidence, owner receipt reference and explicit outcome state.

# Testing

**Proposed; NotRun.** Expose 100 committed, 60 verified and 40 outstanding.
