<!-- Disjoint service and recognized revenue roles; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact Money context separate from service count.

# Does not own

This file does not own recognizing revenue, settling or posting.

# Invariants

Service seven and recognized USD50 separate views; neither inferred from the other.

# Integration

~~~text
Owner service facts and Accounting Money identity
   ↓
Disjoint service and recognized revenue roles
   ↓
Department performance
~~~

# Scalability

Page qualified source groups independently.

# Determinism

Pin exact currency/period and count unit.

# Resource safety

No adding service quantities or double-counting revenue.

# Errors

CurrencyUnknown, RecognitionUnverified.

# Serialization

Store Money and service measures with own receipts.

# Testing

**Proposed; NotRun.** Display 7 and USD50; no extra posting.
