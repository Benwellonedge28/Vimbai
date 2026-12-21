<!-- Partial contractual acceptance by matched delivery; planned design only, no implementation claimed. -->

# Ownership

This file owns accepted units and unresolved obligation remainder on exact line.

# Does not own

This file does not own billing, stock valuation or posting.

# Invariants

Bind current contract edition, obligation line, delivery and accepted measurement. Separate due, arrived, accepted, rejected and pending. A repeated qualified acceptance consumes no additional headroom. Only accepted units become eligible for later billing review.

# Integration

~~~text
Receipt and separate acceptance
   ↓
Partial contractual acceptance by matched delivery
   ↓
Obligation and billing review
~~~

# Scalability

Page exact line evidence at one cut.

# Determinism

Pin contract revision, unit and correction references.

# Resource safety

Guard quantity admission and refuse unknown unit conversion.

# Errors

AcceptanceEvidenceMissing, QuantityBasisMismatch, RevisionConflict.

# Serialization

Contract/obligation/delivery, exact counts/unit and acceptance result.

# Testing

**Proposed; NotRun.** 10 due, 9 arrive, 7 accepted, 3 outstanding. Retry leaves 7 eligible; no bill or journal.
