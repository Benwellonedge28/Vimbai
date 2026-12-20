<!-- Verify original admitted effect; planned design only, no implementation claimed. -->

# Ownership

This file owns Exact durable owner receipt.

# Does not own

This file does not own Creating new application.

# Invariants

Resolve scope and identities; matching totals with swapped creditors do not qualify.

# Integration

~~~text
Accounting owner
   ↓
Verify original admitted effect
   ↓
AP projection
~~~

# Scalability

Index original operation.

# Determinism

Pin scope and digest.

# Resource safety

No fresh ID.

# Errors

ReceiptMismatch.

# Serialization

Creditor, bill and receipt keys.

# Testing

**Proposed; NotRun.** Lost reply resolves once; swapped creditor evidence blocked.
