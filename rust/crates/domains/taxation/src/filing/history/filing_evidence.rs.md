<!-- Tax filing acknowledgement history; planned design only, no implementation claimed. -->

# Ownership

This file owns recording exact return edition, transport evidence and authority outcome separately.

# Does not own

This file does not own filing live returns or settling tax.

# Invariants

Schema-valid is Prepared; ACK qualifies transport only; regulator acceptance, payment and posting each require other proof.

# Integration

~~~text
Versioned return and qualified filing observations
   ↓
Tax filing acknowledgement history
   ↓
Filing history reader
~~~

# Scalability

Page original submission attempts.

# Determinism

Pin return bytes, operation identity and status mapping.

# Resource safety

Do not resubmit while resolving unknown outcome.

# Errors

Unacknowledged, TransportAcknowledged and Accepted differ.

# Serialization

Keep transport and authoritative refs distinct from tax or ledger payment evidence.

# Testing

**Proposed; NotRun.** USD10 return with valid schema and ACK is not accepted, paid or posted.
