<!-- Src Signals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `beneficiary_coverage_signal.rs`, `donor_concentration_signal.rs`, `endowment_preservation_signal.rs`, `fund_depletion_signal.rs`, `funding_gap_signal.rs`, `impact_target_signal.rs`, `intelligence_binding.rs`, `pledge_fulfilment_signal.rs`, `programme_delay_signal.rs`, `restriction_violation_signal.rs`. The pinned owner design declares `src/signals/mod.rs` at line 2169.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

A donation receipt is not a posting receipt; Accounting judges financial meaning and Ledger Services confirms commits. Keep allocations traceable by purpose without duplicate debit or credit. Expose the mapped local interfaces: `beneficiary_coverage_signal.rs`, `donor_concentration_signal.rs`, `endowment_preservation_signal.rs`, `fund_depletion_signal.rs`, `funding_gap_signal.rs`, `grant_expiry_signal.rs`, `grant_reporting_signal.rs`, `impact_target_signal.rs`, `intelligence_binding.rs`, `pledge_fulfilment_signal.rs`, `programme_delay_signal.rs`, `restriction_violation_signal.rs`, `unspent_grant_signal.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `beneficiary_coverage_signal.rs`, `donor_concentration_signal.rs`, `endowment_preservation_signal.rs`, `fund_depletion_signal.rs`, `funding_gap_signal.rs`, `impact_target_signal.rs`, `intelligence_binding.rs`, `pledge_fulfilment_signal.rs`, `programme_delay_signal.rs`, `restriction_violation_signal.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified restricted-fund facts and durable owner evidence
   ↓
Src Signals interface composition
   ↓
Accounting recognition and Ledger Services receipt lookup
~~~

# Scalability

No semantic limit is imposed on eligible signals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnconfirmed`, `PostingUnknown`, `DuplicateSourceFact`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `fund_id`, `economic_event_ref`, `source_evidence_ref`, `recognition_ref`, `posting_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Receipt USD30 and recognition pending do not increase posted ledgers; after a lost posting reply verify original operation before any retry and show exactly one confirmed result. For this module, compare closure over `beneficiary_coverage_signal.rs`, `donor_concentration_signal.rs`, `endowment_preservation_signal.rs`, `fund_depletion_signal.rs`, `funding_gap_signal.rs`, `impact_target_signal.rs`, `intelligence_binding.rs`, `pledge_fulfilment_signal.rs`, `programme_delay_signal.rs`, `restriction_violation_signal.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
