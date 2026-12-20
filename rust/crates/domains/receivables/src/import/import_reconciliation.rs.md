<!-- Validate original debtor mapping after import; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified exact identity or mismatch.

# Does not own

This file does not own Executing payments, handling credentials, external network actions, grants or journal mutation.

# Invariants

Same amount and swapped debtor block.

# Integration

~~~text
Source items and reviewed mappings
   ↓
Validate original debtor mapping after import
   ↓
Authorized administrative or historical monitoring views
~~~

# Scalability

Page scoped native evidence under one immutable covered cut.

# Determinism

Pin original references, native amounts and effective/read versions.

# Resource safety

Retain explicit gaps; no action or disclosure from unqualified state.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry separate observation and durable outcome evidence with exact owner references.

# Testing

**Proposed; NotRun.** An OCR candidate amount is uncertain, so no receivable movement is accepted. Two snapshots with same totals but swapped debtors block cutover.
