<!-- Preserve old configuration with new edition attached; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve old configuration with new edition attached for ConfigRowVersion and original decision receipts.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No rewrite of closed history

# Integration

~~~text
Scoped ConfigRowVersion and original decision receipts
   ↓
Preserve old configuration with new edition attached
   ↓
Authorized configuration revision review
~~~

# Scalability

Page indexed configuration revision records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior configuration revision status and immutable history.

# Serialization

Versioned scope, ConfigRowVersion and original decision receipts, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Changed lineage under equal count blocks migration.
