## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Owner-proven fulfillment observation; planned design only, no implementation claimed. -->

# Ownership

This file owns representing a qualified obligation outcome without claiming settlement or Ledger posting.

# Does not own

This file does not own accepting quantities on another owner's behalf or issuing financial records.

# Invariants

Ordered, dispatched and accepted quantities remain evidence from respective owners. Pending units do not become qualified obligation fulfillment.

# Integration

~~~text
Owner acceptance and scoped original obligation
   ↓
Owner-proven fulfillment observation
   ↓
Economic fact catalogue
~~~

# Scalability

Page accepted portions and distinguish unresolved quantities.

# Determinism

Freeze exact role, amount and evidence edition.

# Resource safety

Keep downstream evidence absent unless independently verified.

# Errors

AcceptanceMissing, RoleMismatch and ScopeMismatch differ.

# Serialization

Store exact owner acceptance separately from price proposal/payment/posting refs.

# Testing

**Proposed; NotRun.** 12 ordered, 10 dispatched and nine accepted qualify nine; USD22.50 proposed is not payable issuance.
