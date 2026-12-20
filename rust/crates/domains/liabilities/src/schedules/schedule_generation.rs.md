<!-- Build schedule candidate from approved dates; planned design only, no implementation claimed. -->

# Ownership

This file owns build schedule candidate from approved dates for TermsRevision, approved dated installments and currency.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Current calculation cannot replace original terms or trigger payment

# Integration

~~~text
Scoped TermsRevision, approved dated installments and currency
   ↓
Build schedule candidate from approved dates
   ↓
Authorized schedule generation view
~~~

# Scalability

Index scoped schedule generation and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous schedule generation unchanged.

# Serialization

Versioned scope, TermsRevision, approved dated installments and currency, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** USD150,250,600 map to approved irregular dates and conserve USD1000.
