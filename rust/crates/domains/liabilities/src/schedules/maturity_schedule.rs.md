<!-- Keep contractual maturities precise; planned design only, no implementation claimed. -->

# Ownership

This file owns keep contractual maturities precise for ScheduleVersion and exact dated flows.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Do not collapse irregular dates into monthly template

# Integration

~~~text
Scoped ScheduleVersion and exact dated flows
   ↓
Keep contractual maturities precise
   ↓
Authorized maturity schedule view
~~~

# Scalability

Use bounded pages and a scoped maturity schedule index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original maturity schedule unchanged.

# Serialization

Versioned scope, ScheduleVersion and exact dated flows, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Three exact installments conserve USD1000.
