<!-- Accounting requests do not prove effects; planned design only, no implementation claimed. -->

# Ownership

This file owns binding verified journal outcome evidence to a scoped compliance assessment.

# Does not own

This file does not own posting journals or clearing a control by status label.

# Invariants

An event containing an Accounting request may be referenced without claiming a posting. Matched owner-issued receipt is separate.

# Integration

~~~text
Accounting request and qualified Ledger Services result
   ↓
Accounting requests do not prove effects
   ↓
Compliance case
~~~

# Scalability

Resolve exact scoped operation; page evidence refs.

# Determinism

Pin original intent and financial effect identity.

# Resource safety

Do not issue posting calls or leak unmatched details.

# Errors

OwnerReceiptMissing and ReceiptMismatch remain unqualified.

# Serialization

Encode request and qualified effect refs as distinct claims.

# Testing

**Proposed; NotRun.** A valid event with no commit receipt yields pending evidence, not Posted or Passed.
