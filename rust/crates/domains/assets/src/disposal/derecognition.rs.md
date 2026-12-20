<!-- Derecognition owner decision binding; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying an asset disposal candidate with a separate Accounting outcome.

# Does not own

This file does not own determining Accounting recognition rules or obtaining sale proceeds.

# Invariants

Derecognized status needs a matching owner decision and, if posted is claimed, independently qualified receipt. Disposal quote only is insufficient.

# Integration

~~~text
Asset disposal evidence and Accounting result reference
   ↓
Derecognition owner decision binding
   ↓
Authorized financial register projection
~~~

# Scalability

Resolve by asset and disposal ref, not global amount lookup.

# Determinism

Pin exact asset/component identity and outcome edition.

# Resource safety

Fail closed without changing the physical register.

# Errors

AwaitingDecision and ReceiptUnverified differ.

# Serialization

Store decision/effect references separately from quote and physical status.

# Testing

**Proposed; NotRun.** Retirement plus USD300 quote and no Accounting decision cannot show derecognized or posted.
