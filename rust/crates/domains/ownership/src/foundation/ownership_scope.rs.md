<!-- Exact issuer, class and holder scope; planned design only, no implementation claimed. -->

# Ownership

This file owns binding authoritative issuer/class/holder identities to each ownership action.

# Does not own

This file does not own Book role assignments or approving transactions.

# Invariants

Equal names are not identity. Book access cannot authorize an unrelated issuer transfer.

# Integration

~~~text
Original request and qualified owner references
   ↓
Exact issuer, class and holder scope
   ↓
Ownership admission
~~~

# Scalability

Index scope tuple; no holder count cap.

# Determinism

Pin immutable identity and recorded edition.

# Resource safety

Avoid cross-issuer evidence disclosure.

# Errors

ScopeMismatch and UnknownIssuedClass differ.

# Serialization

Carry stable identity tuple and lineage separately from Book grant.

# Testing

**Proposed; NotRun.** Same class and holder names across two issuers stay separate; cross-issuer approval fails.
