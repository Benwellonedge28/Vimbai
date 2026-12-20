<!-- Src Transfer Costing interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `cost_based_transfer.rs`, `cross_entity_cost_reconciliation.rs`, `elimination_candidate_reference.rs`, `group_cost_allocation.rs`, `intercompany_cost_assignment.rs`, `intercompany_cost_evidence.rs`, `intercompany_cost_reference.rs`, `internal_transfer_reference.rs`, `marginal_cost_transfer.rs`, `market_based_transfer_reference.rs`, `negotiated_transfer_reference.rs`, `shared_service_cost.rs`, `transfer_cost_policy.rs`, `transfer_cost_reconciliation.rs`, `transfer_cost_result.rs`. The pinned owner design declares `src/transfer_costing/mod.rs` at line 1806.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Never sum mixed currencies before an authorized conversion. Qualify price currency, timestamp, direction and source. A paired transfer or elimination candidate never writes the counterparty ledger. Declare only these mapped child interfaces: `cost_based_transfer.rs`, `cross_entity_cost_reconciliation.rs`, `elimination_candidate_reference.rs`, `group_cost_allocation.rs`, `intercompany_cost_assignment.rs`, `intercompany_cost_evidence.rs`, `intercompany_cost_reference.rs`, `internal_transfer_reference.rs`, `marginal_cost_transfer.rs`, `market_based_transfer_reference.rs`, `negotiated_transfer_reference.rs`, `shared_service_cost.rs`, `transfer_cost_policy.rs`, `transfer_cost_reconciliation.rs`, `transfer_cost_result.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `cost_based_transfer.rs`, `cross_entity_cost_reconciliation.rs`, `elimination_candidate_reference.rs`, `group_cost_allocation.rs`, `intercompany_cost_assignment.rs`, `intercompany_cost_evidence.rs`, `intercompany_cost_reference.rs`, `internal_transfer_reference.rs`, `marginal_cost_transfer.rs`, `market_based_transfer_reference.rs`, `negotiated_transfer_reference.rs`, `shared_service_cost.rs`, `transfer_cost_policy.rs`, `transfer_cost_reconciliation.rs`, `transfer_cost_result.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified currency/FX and paired entity evidence
   ↓
Src Transfer Costing interface composition
   ↓
cross-Book cost and elimination candidate review
~~~

# Scalability

No semantic limit is imposed on legitimate transfer costing module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`QuoteMissing`, `CurrencyMismatch`, `CounterpartyUnverified`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `FromBookId`, `ToBookId`, `Currency`, `QuoteId`, `QuoteDirection`, `EffectiveAt`, `PolicyRevision`, `IntercompanyRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 100 and EUR 100 remain a basket. If and only if an approved quote is 1.20 USD/EUR at cutoff, the USD view is USD 220 with both underlying amounts preserved. For this module, compare closure over `cost_based_transfer.rs`, `cross_entity_cost_reconciliation.rs`, `elimination_candidate_reference.rs`, `group_cost_allocation.rs`, `intercompany_cost_assignment.rs`, `intercompany_cost_evidence.rs`, `intercompany_cost_reference.rs`, `internal_transfer_reference.rs`, `marginal_cost_transfer.rs`, `market_based_transfer_reference.rs`, `negotiated_transfer_reference.rs`, `shared_service_cost.rs`, `transfer_cost_policy.rs`, `transfer_cost_reconciliation.rs`, `transfer_cost_result.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
