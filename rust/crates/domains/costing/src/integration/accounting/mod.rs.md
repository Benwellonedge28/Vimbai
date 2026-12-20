<!-- Src Integration Accounting interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_cost_evidence.rs`, `cost_of_sales_candidate.rs`, `cost_recognition_candidate.rs`, `expense_classification_reference.rs`, `inventory_cost_candidate.rs`. The pinned owner design declares `src/integration/accounting/mod.rs` at line 2567.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Caller verifies the owning boundary and maps evidence explicitly; no simulated success is written to actual financial results. Do not set financial recognition status or construct a journal in Costing. Link Accounting’s independent decision and posting receipt. Declare only these mapped child interfaces: `accounting_cost_evidence.rs`, `cost_of_sales_candidate.rs`, `cost_recognition_candidate.rs`, `expense_classification_reference.rs`, `inventory_cost_candidate.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `accounting_cost_evidence.rs`, `cost_of_sales_candidate.rs`, `cost_recognition_candidate.rs`, `expense_classification_reference.rs`, `inventory_cost_candidate.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified costing candidate
   ↓
Src Integration Accounting interface composition
   ↓
Accounting decision and recognition
~~~

# Scalability

No semantic limit is imposed on legitimate integration / accounting module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceUnqualified`, `ReceiptMissing`, `ScopeMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `Scope`, `SourceOwner`, `ReferenceKind`, `SourceRevision`, `EvidenceStatus`, `DecisionOwner`, `OriginalOperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Show that source permission and evidence are evaluated independently; same amount under a different object and missing independently durable receipt both fail confirmation. For this module, compare closure over `accounting_cost_evidence.rs`, `cost_of_sales_candidate.rs`, `cost_recognition_candidate.rs`, `expense_classification_reference.rs`, `inventory_cost_candidate.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
