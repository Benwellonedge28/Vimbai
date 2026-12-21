<!-- Keep historic unit membership exact; planned design only, no implementation claimed. -->

# Ownership

This file owns keep historic unit membership exact for UnitId, mapped components and scope cut.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Do not infer relationship by overlapping labels

# Integration

~~~text
Scoped UnitId, mapped components and scope cut
   ↓
Keep historic unit membership exact
   ↓
Authorized cash generating units review
~~~

# Scalability

Use scoped cash generating units indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous cash generating units status.

# Serialization

Versioned scope, UnitId, mapped components and scope cut, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Changed component assignments fail migration.
