<!-- Exact leave balance read; planned design only, no implementation claimed. -->

# Ownership

This file owns derive available entitlement from qualified moves.

# Does not own

This file does not own approving leave or reimbursement.

# Invariants

2.50 minus one admitted 0.75 day consumption equals 1.75; duplicate delivery does not reduce further.

# Integration

~~~text
Owner opening balance and scoped movement receipts
   ↓
Exact leave balance read
   ↓
Leave display
~~~

# Scalability

Page original movements by stable ID.

# Determinism

Use exact unit and date basis.

# Resource safety

Never fold pending request or mixed units into custody.

# Errors

BalanceIncomplete, UnitMismatch.

# Serialization

Carry exact spendable and independently held quantity states.

# Testing

**Proposed; NotRun.** Duplicate delivery remains 1.75 and no missing-to-zero.
