<!-- Remittance evidence separate from collection; planned design only, no implementation claimed. -->

# Ownership

This file owns bind externally verified remittance fact.

# Does not own

This file does not own initiating funds transfer or journal posting.

# Invariants

Expected USD20, independently collected USD12 and remitted USD8 leave USD4 collection/remittance gap only.

# Integration

~~~text
Payments observation and scoped collection evidence
   ↓
Remittance evidence separate from collection
   ↓
Transport finance read model
~~~

# Scalability

Page distinct occurrences without aggregating mixed currencies.

# Determinism

Pin cutoff and denomination.

# Resource safety

Never infer remittance from expected fare or collection.

# Errors

RemittanceUnknown and ReceiptMismatch.

# Serialization

Keep three Money facts and receipts separate.

# Testing

**Proposed; NotRun.** Report USD4 gap with no posted value.
