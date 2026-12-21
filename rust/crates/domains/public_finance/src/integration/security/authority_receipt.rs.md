<!-- Authority Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the authority receipt contract for Public Finance `integration/security`. Planned target `src/integration/security/authority_receipt.rs` appears in the [pinned master](../../../PUBLIC-FINANCE-DESIGN.md) at source line 3207. No Rust crate exists here at this pin. The pinned owner design declares `src/integration/security/authority_receipt.rs` at line 3207.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

A handoff preserves authoritative source identity and its current lifecycle without duplicating owner state. Do not equate a reference with permission or a response with a verified durable effect. Require independent current grants; no old approvals reused after revocation. Authority receipt binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

# Integration

~~~text
current authority evidence
   ↓
Authority Receipt
   ↓
protected fiscal scopes
~~~

# Scalability

No semantic limit is imposed on eligible authority receipt inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `SourceOwner`, `SourceRef`, `Revision`, `Currency`, `EffectivePeriod`, `AuthorityReceipt`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. In a fixture an approval and a budget reservation exist but no eligible verified posting has occurred. Cross-crate output preserves each separate state; only independently backed receipts may qualify the associated effect. For the authority receipt boundary, assert the named invariant without changing owner state; record missing coverage separately.
