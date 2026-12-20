<!-- Purchases ledger / control account reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the control account reference contract for Payables `purchases_ledger/control`. The planned target `src/purchases_ledger/control/control_account_reference.rs` appears in the [pinned master](../../../PAYABLES-DESIGN.md) at source line 589.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants. No protected action is initiated by this companion.

# Invariants

Keep creditor and obligation identity separate from names, payee instructions and source documents. Preserve original signed movement history; use qualified source evidence for open amounts and never infer a payable from dispatch or a purchase order alone. Control account reference carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence. Keep submitted, matched, approved and applied evidence distinct; a matching or approval status alone neither moves funds nor posts a ledger effect.

# Integration

~~~text
qualified supplier, obligation and original document evidence
   ↓
Purchases ledger / control account reference
   ↓
scoped open payables and controls
~~~

# Scalability

No semantic limit is imposed on eligible control account reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `ObligationDuplicate`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CreditorId`, `ObligationId`, `SourceDocumentRef`, `BookScope`, `SourceRevision`, `Currency`, `Amount`, `DueBasis`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Control account reference carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence. The latter must retain prior qualified state and cannot grant authority. Use the same amount with a different Book, source edition or scoped counterparty as the adjacent rejection case.
