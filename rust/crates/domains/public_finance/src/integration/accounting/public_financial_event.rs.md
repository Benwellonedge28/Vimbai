<!-- Public_Finance public financial event contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the public financial event contract for Public Finance `integration/accounting`. Planned target `src/integration/accounting/public_financial_event.rs` appears in the pinned master at source line 3142. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

A handoff preserves authoritative source identity and its current lifecycle without duplicating owner state. Do not equate a reference with permission or a response with a verified durable effect. Never construct a journal or treat fiscal approval as financial recognition. Attach public financial event to the qualified integration / accounting record and keep its issuer, authority context and evidentiary status explicit.

# Integration

~~~text
qualified fiscal evidence
   ↓
Public_Finance public financial event contract
   ↓
Accounting recognition and financial snapshot
~~~

# Scalability

No semantic limit is imposed on eligible public financial event inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `SourceUnqualified`, `AuthorityMismatch`, `ReceiptMissing`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `BookId`, `SourceOwner`, `SourceRef`, `Revision`, `Currency`, `EffectivePeriod`, `AuthorityReceipt`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** In a fixture an approval and a budget reservation exist but no eligible verified posting has occurred. Cross-crate output preserves each separate state; only independently backed receipts may qualify the associated effect. Separate synthetic fixture: Deliver public financial event input twice and vary transport timestamps without changing its owner event ID/revision. The second delivery is not a new business event; records and amounts are not duplicated.
