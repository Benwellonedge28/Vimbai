<!-- Payables non cash settlement binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the non cash settlement binding contract for Payables `settlements/methods`. The planned target `src/settlements/methods/non_cash_settlement_binding.rs` appears in the pinned master at source line 1310.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Proposals are inert and never execute payments or create settlement. Verify settlement evidence, then allocate once against an eligible obligation; conserve applied plus unapplied under exact currency. Retained or prepaid amounts stay classified rather than netted by default. For non cash settlement binding, distinguish proposed, instructed, observed, cleared and independently settled. Records and reads must never submit external payment or execute a trade.

# Integration

~~~text
observed settlement and qualified planning inputs
   ↓
Payables non cash settlement binding contract
   ↓
approved allocation and outstanding-balance review
~~~

# Scalability

No semantic limit is imposed on eligible non cash settlement binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `AllocationConflict`, `ReceiptMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObligationId`, `SettlementRef`, `AllocationId`, `Applied`, `Unapplied`, `Currency`, `RetentionRef`, `ApprovalRef`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** USD 100 due and observed USD 30 payment remain USD 100 due until verified application. Applying once makes USD 70 due; duplicate retry cannot reduce it again or mark the rest paid. Verify the non cash settlement binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
