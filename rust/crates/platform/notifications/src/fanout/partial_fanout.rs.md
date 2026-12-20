<!-- Independent recipient fanout outcomes; planned design only, no implementation claimed. -->

# Ownership

This file owns aggregating outcome and eligibility for the pinned fanout set.

# Does not own

This file does not own claiming delivery from generation or exposing membership.

# Invariants

Per-recipient eligibility and confirmed evidence remain independent; revoked item is blocked without falsifying others.

# Integration

~~~text
Stable fanout set and current scoped decisions
   ↓
Independent recipient fanout outcomes
   ↓
Status projection and resume planner
~~~

# Scalability

Fold one partition at a time with resumable cursor.

# Determinism

Freeze set membership; bind current decision per recipient.

# Resource safety

Never expose co-recipient metadata.

# Errors

Partial, RecipientBlocked and Unconfirmed are not complete delivery.

# Serialization

Keep recipient states separate from delivery evidence and checkpoints.

# Testing

**Proposed; NotRun.** Stage three; revoke one before effect; report two eligible and one blocked without claiming receipt.
