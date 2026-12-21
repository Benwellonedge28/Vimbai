<!-- Require observed impact witness; planned design only, no implementation claimed. -->

# Ownership

This file owns Measured/unknown impact result.

# Does not own

This file does not own Financing actions, cash custody, publication or access grants.

# Invariants

No observation does not mean zero impact or pass.

# Integration

~~~text
Programme indicators and measured evidence
   ↓
Require observed impact witness
   ↓
Authorized administrative and evidence views
~~~

# Scalability

Page scoped entities under fixed owner cuts.

# Determinism

Pin original IDs and rule/effective editions.

# Resource safety

No implicit state changes or disclosure from a read.

# Errors

ScopeDenied, EvidenceIncomplete.

# Serialization

Retain exact source refs and admissible status separately.

# Testing

**Proposed; NotRun.** **NotRun.** With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance.
