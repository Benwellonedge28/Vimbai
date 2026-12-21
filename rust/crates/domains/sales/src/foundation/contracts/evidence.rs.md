<!-- Result evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify owner outcomes for Sales consumers.

# Does not own

This file does not own Payment, settlement or Ledger proof creation.

# Invariants

Paid label and posted marker are independent

# Integration

~~~text
Invoicing and Ledger owners
   ↓
Result evidence
   ↓
Sales status read model
~~~

# Scalability

Read owner evidence at explicit cut

# Determinism

Same owner facts produce same result on replay

# Resource safety

Keep secrets out of evidence payload

# Errors

Unknown proof does not downgrade posted to unposted

# Serialization

Typed owner, kind, receipt and cut

# Testing

**Proposed; NotRun.** Invoice returns paid with journal false
