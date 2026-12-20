<!-- Read property references and right-of-use independently; planned design only, no implementation claimed. -->

# Ownership

This file owns read property references and right-of-use independently for PropertyId and qualified title/custody proof.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Do not infer actual title by descriptive address

# Integration

~~~text
Scoped PropertyId and qualified title/custody proof
   ↓
Read property references and right-of-use independently
   ↓
Authorized property review
~~~

# Scalability

Use scoped property indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous property status.

# Serialization

Versioned scope, PropertyId and qualified title/custody proof, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Owned and leased records stay independent.
