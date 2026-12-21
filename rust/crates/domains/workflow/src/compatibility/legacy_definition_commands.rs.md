<!-- Legacy definition read compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve historical response without upgrading qualification.

# Does not own

This file does not own deploying new handlers or posting.

# Invariants

Legacy completed labels without requests remain reproducible, but new output clearly simulated/not dispatched.

# Integration

~~~text
Pinned legacy state and qualified evidence lookup
   ↓
Legacy definition read compatibility
   ↓
Legacy adapter
~~~

# Scalability

Page old definitions independently.

# Determinism

Keep schema edition and stored statuses.

# Resource safety

Do not present legacy alias as owner receipt.

# Errors

LegacyUnqualified, ReceiptMissing.

# Serialization

Persist distinct legacy label and evidence status.

# Testing

**Proposed; NotRun.** Two legacy completed steps without requests yield no qualified downstream actions.
