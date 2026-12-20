<!-- Track provisional basis; planned design only, no implementation claimed. -->

# Ownership

This file owns Display forecast input with missing actuals identified.

# Does not own

This file does not own Valuation, payable or Ledger.

# Invariants

Estimated freight cannot silently become qualified cost

# Integration

~~~text
Forecast references and as-available confirmed sources
   ↓
Track provisional basis
   ↓
Trade review
~~~

# Scalability

Page components and provenance

# Determinism

Pin estimate time and compare at same cut

# Resource safety

Keep analytical status separate from posting

# Errors

Stale projection is visibly advisory

# Serialization

Estimate rev, expected component status

# Testing

**Proposed; NotRun.** Two estimated inputs and one actual still marked provisional
