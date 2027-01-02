<!-- Book history across profile transitions; planned design only, no implementation claimed. -->

# Ownership

This file owns stable Book-scoped snapshot history and lineage.

# Does not own

This file does not own assigning ownership or granting access.

# Invariants

Same-owner profile edition change retains prior history; separately created Company must not inherit unrelated records.

# Integration

~~~text
Verified snapshots and profile change
   ↓
Book history across profile transitions
   ↓
Authorized Book history
~~~

# Scalability

Page snapshots per Book.

# Determinism

Pin Book identity and snapshot cutoff.

# Resource safety

Do not include unrelated member data in history.

# Errors

BookMismatch differs from SnapshotMissing.

# Serialization

Store Book, snapshot, predecessor and authority observation refs.

# Testing

**Proposed; NotRun.** Same-owner Hustle profile change retains history; separately created Company has none imported.

## As built, 2027-01-02

Built in `history.rs`. Tested by `a_separate_company_sees_none_of_another_books_snapshots`.
