<!-- Renunciation preserves entitlement unit conservation; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified renunciation evidence for a scoped existing entitlement.

# Does not own

This file does not own taking securities orders, transferring title or initiating payment.

# Invariants

Bind original issuer, class, record date and admitted beneficiary. Renounced units cannot be accepted again; constrain cumulative accepted and renounced units by authorized entitlement. Retain exact historical evidence; no outstanding issuance effect assumed.

# Integration

~~~text
Authorized entitlement and renunciation evidence
   ↓
Renunciation preserves entitlement unit conservation
   ↓
Rights review and qualified register intake
~~~

# Scalability

Check complete capacity even when history paged.

# Determinism

Pin exact revision and original event.

# Resource safety

Use conditional conservation and no payment.

# Errors

EntitlementExceeded, StaleRecordDate, BeneficiaryMismatch.

# Serialization

Issuer/class/entitlement/beneficiary IDs and exact units, disposition.

# Testing

**Proposed; NotRun.** 10 entitled, 4 renounced once: proposed acceptance of 7 fails and 6 can qualify once.
