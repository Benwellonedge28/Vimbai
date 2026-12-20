<!-- Actual charge separate from calculated amount; planned design only, no implementation claimed. -->

# Ownership

This file owns bind independently issued charge document.

# Does not own

This file does not own issuing invoice or settling funds.

# Invariants

USD14 candidate from seven accepted × USD2 lacks actual charge receipt; cannot be called invoiced.

# Integration

~~~text
Candidate basis and authorized actual charge reference
   ↓
Actual charge separate from calculated amount
   ↓
Freight charge view
~~~

# Scalability

Resolve per original scoped charge.

# Determinism

Match exact booked amount and currency with receipt scope.

# Resource safety

No inference from equal USD amounts alone.

# Errors

ChargeDocumentUnverified, ReceiptMismatch.

# Serialization

Keep estimate, candidate and actual references separate.

# Testing

**Proposed; NotRun.** Withhold issued document and preserve USD14 draft only.
