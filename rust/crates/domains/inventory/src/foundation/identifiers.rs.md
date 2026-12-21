<!-- Scope stock identifiers; planned design only, no implementation claimed. -->

# Ownership

This file owns scope stock identifiers for ItemId, BookId and catalogue edition.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Barcode remains an alias and cannot merge canonical item keys

# Integration

~~~text
Scoped ItemId, BookId and catalogue edition
   ↓
Scope stock identifiers
   ↓
Authorized identifiers view
~~~

# Scalability

Index by scoped identifiers key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for identifiers.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ItemId, BookId and catalogue edition, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Same barcode across editions retains distinct stock records.
