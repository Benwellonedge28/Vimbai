<!-- Qualified available balance; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting independently observed available balance.

# Does not own

This file does not own authorizing spending or moving money.

# Invariants

Placeholder zero and posted balances do not prove availability; separate restrictions do not automatically qualify a derived amount.

# Integration

~~~text
Bank observation and restriction evidence
   ↓
Qualified available balance
   ↓
Position reader
~~~

# Scalability

Page account snapshots by currency.

# Determinism

Freeze basis, account and time.

# Resource safety

Never expose stale data as spend instructions.

# Errors

Missing, Stale and UnsupportedBasis differ.

# Serialization

Record exact value, currency, basis, time and qualification tag.

# Testing

**Proposed; NotRun.** USD100 observed and USD20 restriction do not prove spendable USD80.
