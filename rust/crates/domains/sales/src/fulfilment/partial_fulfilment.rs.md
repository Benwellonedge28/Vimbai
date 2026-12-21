<!-- Sales contract: partial fulfilment; planned design only, no implementation claimed. -->

# Ownership

This file owns Record qualified staged outcome shadows.

# Does not own

This file does not own Receipt or inspection authority.

# Invariants

Independent delivery and acceptance dimensions remain separate

# Integration

~~~text
Warehouse and purchaser receipt evidence
   ↓
Sales contract: partial fulfilment
   ↓
Sales reporting
~~~

# Scalability

Index milestones by scoped order line

# Determinism

Same owner event cannot increment twice

# Resource safety

No inferred acceptance from lesser counts

# Errors

Inconsistent scope flags pending review

# Serialization

Dispatch, delivery, acceptance evidence IDs

# Testing

**Proposed; NotRun.** Eight dispatched seven delivered six accepted
