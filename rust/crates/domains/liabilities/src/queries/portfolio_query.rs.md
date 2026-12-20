<!-- Return denominated exposure without assumed FX; planned design only, no implementation claimed. -->

# Ownership

This file owns return denominated exposure without assumed fx for PortfolioCut, currency and qualified reports.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Do not collapse USD and ZWG absent basis

# Integration

~~~text
Scoped PortfolioCut, currency and qualified reports
   ↓
Return denominated exposure without assumed FX
   ↓
Authorized portfolio query review
~~~

# Scalability

Page scoped portfolio query under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous portfolio query unchanged.

# Serialization

Versioned scope, PortfolioCut, currency and qualified reports, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** USD1000 and ZWG500 separate.
