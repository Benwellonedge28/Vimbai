<!-- Original internal movement reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciling unknown outcome from the authoritative original movement record.

# Does not own

This file does not own committing a new movement or initiating a bank transfer.

# Invariants

Lost replies resolve original operation by qualified owner evidence. An internal movement does not imply money left bank.

# Integration

~~~text
Scoped original intent and owner receipt
   ↓
Original internal movement reconciliation
   ↓
Treasury position reader
~~~

# Scalability

Page unresolved operations by stable ID.

# Determinism

Match exact accounts, values and original intent revision.

# Resource safety

Do not retry writes from a status-only read.

# Errors

CommitUnknown, ReceiptConflict and ConfirmedInternal differ.

# Serialization

Distinguish internal owner outcome from external settlement evidence.

# Testing

**Proposed; NotRun.** Lose the response after an internal movement, resolve once and observe no new cash record or bank transfer.
