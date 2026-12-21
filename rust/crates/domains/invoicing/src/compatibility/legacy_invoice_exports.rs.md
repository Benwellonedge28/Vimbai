<!-- Export legacy representation only to authorized viewers; planned design only, no implementation claimed. -->

# Ownership

This file owns Legacy response artifact or refusal.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Export does not issue number, dispatch, or proof of receipt.

# Integration

~~~text
Existing invoice edition and current export scope
   ↓
Export legacy representation only to authorized viewers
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
