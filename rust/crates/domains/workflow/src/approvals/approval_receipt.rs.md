<!-- Qualified manual approval receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns read approved decision bound to exact original request.

# Does not own

This file does not own executing work.

# Invariants

R1 receipt applies only to reviewed revision and live authority; newer intent needs independent approval.

# Integration

~~~text
Approved request and independent receipt
   ↓
Qualified manual approval receipt
   ↓
Protected admission
~~~

# Scalability

Index by original scoped ID.

# Determinism

Verify exact decision version and scope.

# Resource safety

Do not disclose withheld inputs in mismatch diagnostics.

# Errors

ReceiptMissing, RevisionMismatch.

# Serialization

Store opaque receipt and original proposal ref.

# Testing

**Proposed; NotRun.** Attempt R1 on R2 and refuse without effect.
