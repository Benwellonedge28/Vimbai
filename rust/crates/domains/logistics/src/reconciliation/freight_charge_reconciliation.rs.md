<!-- Qualified charge reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns compare candidate and independent billing/settlement evidence without conflating roles.

# Does not own

This file does not own posting or payment execution.

# Invariants

An invoice claim USD20 for ten dispatched cannot settle qualified basis USD14 for seven accepted.

# Integration

~~~text
Rate receipt, exact acceptance and invoice claim
   ↓
Qualified charge reconciliation
   ↓
Financial discrepancy review
~~~

# Scalability

Page native-currency comparables.

# Determinism

Freeze basis and invoice revision.

# Resource safety

Keep draft and bank state separate.

# Errors

ChargeVariance, SettlementUnknown.

# Serialization

Persist native amounts and explicit scope comparison.

# Testing

**Proposed; NotRun.** 20 vs 14 leaves variance and no posted result.
