<!-- Receipt-backed performance denominator; planned design only, no implementation claimed. -->

# Ownership

This file owns project dispatch and independently confirmed receipt evidence.

# Does not own

This file does not own suspending or awarding suppliers.

# Invariants

Ten dispatches and seven confirmed receipts use separate measures; dispatch alone proves no completion.

# Integration

~~~text
Scoped delivery observations and owner receipts
   ↓
Receipt-backed performance denominator
   ↓
Supplier performance views
~~~

# Scalability

Use bounded as-of pages with coverage marker.

# Determinism

Freeze period and per-source cut.

# Resource safety

Suppress unauthorized supplier details.

# Errors

PartialCoverage differs from explicit zero.

# Serialization

Retain denominators, evidence references and edition.

# Testing

**Proposed; NotRun.** Verify 10 dispatches and 7 receipts, no eligibility mutation.
