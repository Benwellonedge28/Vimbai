<!-- Demand status independent from order; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve approved demand as a requisition.

# Does not own

This file does not own issuing a purchase order or changing stock/payables.

# Invariants

Approved need for twelve lacks purchasing authority, so remains demand only.

# Integration

~~~text
Qualified requisition approval and authority lookup
   ↓
Demand status independent from order
   ↓
Purchase proposal planner
~~~

# Scalability

Page by Book and lifecycle state.

# Determinism

Bind approval to exact demand revision.

# Resource safety

Blocked downstream path emits no commercial effects.

# Errors

ApprovedDemand and PurchaseNotAuthorized distinct.

# Serialization

Store order link only when independently qualified.

# Testing

**Proposed; NotRun.** Verify approval of twelve without order, stock or payable.
