<!-- Restricted and available fiscal resources; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting separately qualified resources by currency and restriction.

# Does not own

This file does not own authorizing draws or instructing funds transfer.

# Invariants

Restricted and available pools cannot merge by nominal amount. Guarantees stay exposure unless owner qualifies actual liability.

# Integration

~~~text
Frozen resources and qualification evidence
   ↓
Restricted and available fiscal resources
   ↓
Fiscal resource view
~~~

# Scalability

Accumulate by scoped currency and restriction.

# Determinism

Pin exact amounts, cutoff and evidence editions.

# Resource safety

Ineligible sources may not become spendable through display.

# Errors

UnverifiedAvailability and CurrencyIncompatible differ.

# Serialization

Store per-scope currency, exact amount and qualification tag.

# Testing

**Proposed; NotRun.** USD100 available and EUR100 restricted are separate; no 200 total and no draw.
