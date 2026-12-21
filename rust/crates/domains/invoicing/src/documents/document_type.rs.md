<!-- Preserve artifact classification; planned design only, no implementation claimed. -->

# Ownership

This file owns Document kind plus independent issue and delivery states.

# Does not own

This file does not own External transfer, funding, communications, owner posting or changing source scope.

# Invariants

Import copy does not establish a fresh issuance.

# Integration

~~~text
Versioned source types and allowed formats
   ↓
Preserve artifact classification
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
