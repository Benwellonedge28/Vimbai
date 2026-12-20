<!-- Src Supplementary Charges interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_driver_evidence.rs`, `charge_reference.rs`, `customs_reference.rs`, `freight_reference.rs`, `handling_reference.rs`, `installation_reference.rs`, `insurance_reference.rs`, `packaging_reference.rs`, `reconciliation.rs`, `service_charge_reference.rs`. The pinned owner design declares `src/supplementary_charges/mod.rs` at line 1239.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Export stable approved interfaces for `allocation_driver_evidence.rs`, `charge_reference.rs`, `customs_reference.rs`, `freight_reference.rs`, `handling_reference.rs`, `installation_reference.rs`, `insurance_reference.rs`, `packaging_reference.rs`, `reconciliation.rs`, `service_charge_reference.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope. Verify the declared composition of these previously qualified child contracts: `allocation_driver_evidence.rs`, `charge_reference.rs`, `customs_reference.rs`, `freight_reference.rs`, `handling_reference.rs`, `installation_reference.rs`, `insurance_reference.rs`, `packaging_reference.rs`, `reconciliation.rs`, `service_charge_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved charge source and owner allocations
   ↓
Src Supplementary Charges interface composition
   ↓
Purchases cost evidence readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by charge ID and qualified allocation version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for charge identity, amount/currency, scope and allocated share. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** Charge and discount basis. USD 0.03 authorized shared charge allocated USD 0.01 and USD 0.02 on the approved exact basis must sum once. Do not net unrelated currency or duplicate supplementary charge already included in unit price. Released retention and qualified rebate do not prove settled money. For this module, compare closure over `allocation_driver_evidence.rs`, `charge_reference.rs`, `customs_reference.rs`, `freight_reference.rs`, `handling_reference.rs`, `installation_reference.rs`, `insurance_reference.rs`, `packaging_reference.rs`, `reconciliation.rs`, `service_charge_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
