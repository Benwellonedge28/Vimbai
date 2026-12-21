<!-- Require independently proved dispatch outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns Delivered/Generated/unverified classifications.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Generated artifact not received or delivered.

# Integration

~~~text
Issued artifact and qualified delivery receipt
   ↓
Require independently proved dispatch outcome
   ↓
Authorized document and accounting evidence views
~~~

# Scalability

Page scoped history and receipts pinned to exact requested cut.

# Determinism

Retain original ID, currency, effective status and source version.

# Resource safety

No stale data or missing proof can qualify protected effect.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Version exact underlying scoped references and evidence classes.

# Testing

**Proposed; NotRun.** A structurally valid invoice is rendered but dispatch evidence is absent. Keep Generated rather than Delivered; imported copies cannot create new issued invoice numbers.
