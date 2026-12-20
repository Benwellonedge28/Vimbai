<!-- Historical scoped assignment verification; planned design only, no implementation claimed. -->

# Ownership

This file owns compare role/department lineage across exact time cuts.

# Does not own

This file does not own moving legitimate records to same-name unit.

# Invariants

Same name across Books and changed department intervals don't justify source identity rewrites.

# Integration

~~~text
Qualified current and earlier assignment receipts
   ↓
Historical scoped assignment verification
   ↓
Departmental/HR reconciliation
~~~

# Scalability

Compare scoped original stable pairs.

# Determinism

Match exact time and revision separately.

# Resource safety

No cross-Book implicit joins.

# Errors

AssignmentLineageMismatch.

# Serialization

Keep source/target IDs and proofs separately.

# Testing

**Proposed; NotRun.** Reassignment changes current, never original scope.
