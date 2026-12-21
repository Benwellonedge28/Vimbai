<!-- Receipt line evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns retain quantity-role separation by ordered line and receipt.

# Does not own

This file does not own cost or ledger recognition.

# Invariants

Ten ordered, nine dispatched, eight arrived and seven accepted; track one received but not accepted.

# Integration

~~~text
Supplier dispatch, site receipt and inspector proof
   ↓
Receipt line evidence
   ↓
Inventory receipt owner
~~~

# Scalability

Page line/lot evidence without semantic caps.

# Determinism

Bind exact source revisions and distinct counters.

# Resource safety

Conserve accepted and held slices; no phantom arrival.

# Errors

CoverageGap and InvalidDisposition differ.

# Serialization

Version exact quantities by evidence role and IDs.

# Testing

**Proposed; NotRun.** Assert 10/9/8/7 independently; no ledger effect.
