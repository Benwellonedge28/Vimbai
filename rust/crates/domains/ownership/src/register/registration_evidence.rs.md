<!-- Qualify registration independently of finance; planned design only, no implementation claimed. -->

# Ownership

This file owns source-classified registration receipt and outstanding financial evidence refs.

# Does not own

This file does not own cash receipt confirmation or Ledger outcomes.

# Invariants

Registered units and subscription basis do not prove paid; join only direct scoped evidence

# Integration

~~~text
Register and Finance evidence owners
   ↓
Qualify registration independently of finance
   ↓
Ownership reports
~~~

# Scalability

Index exact receipt scope and recorded cut

# Determinism

Freeze registration and receipt histories independently

# Resource safety

Do not project posted until Ledger supplies owned receipt

# Errors

SettlementUnconfirmed

# Serialization

RegistrationReceipt and optional CashEvidenceRef, LedgerReceiptRef

# Testing

**Proposed; NotRun.** Ten shares at USD2 with USD12 confirmed leaves USD8 unpaid.
