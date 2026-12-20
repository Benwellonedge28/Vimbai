<!-- Src Contract Liabilities interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `advance_receipts.rs`, `consideration_received.rs`, `contract_reference.rs`, `customer_deposits.rs`, `performance_reference.rs`, `reconciliation.rs`, `refund_obligation.rs`, `release_effect.rs`. The pinned owner design declares `src/contract_liabilities/mod.rs` at line 550.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`advance_receipts`, `consideration_received`, `contract_reference`, `customer_deposits`, `performance_reference`, `reconciliation`, `refund_obligation`, `release_effect`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `advance_receipts.rs`, `consideration_received.rs`, `contract_reference.rs`, `customer_deposits.rs`, `performance_reference.rs`, `reconciliation.rs`, `refund_obligation.rs`, `release_effect.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Contract entitlement and Accounting recognition
   ↓
Src Contract Liabilities interface composition
   ↓
Liability performance obligation facts
~~~

# Scalability

No semantic limit is imposed on valid contract liabilities records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by approved interval, liability identity and owner line ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Reserve each eligible component once by atomic scoped operation; bound batch size via policy and record interrupted work.

# Errors

Use typed outcomes for EvidenceMissing / ComponentOverlap / OutcomeUnknown / AllocationConflict. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `contract_ref`, `consideration_ref`, `performance_ref`, `currency`, `scope`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Accrual and payable overlap (NotRun). Accepted service supports a USD100 accrual. A verified USD80 invoice applies to the same original obligation, leaving USD20 unbilled and USD80 invoiced under approved Accounting treatment, not USD180 owed. Same invoice import replay does not increase either amount. Preserve original journal, use approved reversal/correction linkage and exclude an invoice with wrong supplier or scope. For this module, compare closure over `advance_receipts.rs`, `consideration_received.rs`, `contract_reference.rs`, `customer_deposits.rs`, `performance_reference.rs`, `reconciliation.rs`, `refund_obligation.rs`, `release_effect.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
