<!-- Version item master changes; planned design only, no implementation claimed. -->

# Ownership

This file owns version item master changes for ItemId, expected revision and approved patch.

# Does not own

This file does not own equipment control, physical procedures, accounting, or Ledger posting.

# Invariants

Latest changes affect new bindings only

# Integration

~~~text
Scoped ItemId, expected revision and approved patch
   ↓
Version item master changes
   ↓
Authorized item revision view
~~~

# Scalability

Index by scoped item revision key and bounded cursor; keep complete history.

# Determinism

Use exact identity and fixed source revisions for item revision.

# Resource safety

Validate Book scope before external joins; retain only authorized evidence.

# Errors

EvidenceMissing or RevisionConflict leaves original authoritative records unchanged.

# Serialization

Book scope, ItemId, expected revision and approved patch, observed cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Barcode rename does not relabel old movement item IDs.
