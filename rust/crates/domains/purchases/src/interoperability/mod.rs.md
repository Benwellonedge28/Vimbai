<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `compatibility.rs`, `credit_note_mapping.rs`, `currency_mapping.rs`, `debit_note_mapping.rs`, `invoice_mapping.rs`, `purchase_line_mapping.rs`, `purchase_mapping.rs`, `receipt_mapping.rs`, `return_mapping.rs`, `supplier_mapping.rs`, `unit_mapping.rs`, `validation.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 2725.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. Expose the mapped local interfaces: `compatibility.rs`, `credit_note_mapping.rs`, `currency_mapping.rs`, `debit_note_mapping.rs`, `invoice_mapping.rs`, `purchase_line_mapping.rs`, `purchase_mapping.rs`, `receipt_mapping.rs`, `return_mapping.rs`, `supplier_mapping.rs`, `unit_mapping.rs`, `validation.rs`. Loading a module does not activate permissions or change durable state. Expose each previously verified child interface only in its declared role: `compatibility.rs`, `credit_note_mapping.rs`, `currency_mapping.rs`, `debit_note_mapping.rs`, `invoice_mapping.rs`, `purchase_line_mapping.rs`, `purchase_mapping.rs`, `receipt_mapping.rs`, `return_mapping.rs`, `supplier_mapping.rs`, `unit_mapping.rs`, `validation.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized purchase-event evidence and current audience
   ↓
Src Interoperability module boundary
   ↓
owned inventory, payables and reporting interfaces
~~~

# Scalability

No semantic limit is imposed on eligible interoperability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted. In a synthetic composition fixture, import each previously qualified child (`compatibility.rs`, `credit_note_mapping.rs`, `currency_mapping.rs`, `debit_note_mapping.rs`, `invoice_mapping.rs`, `purchase_line_mapping.rs`, `purchase_mapping.rs`, `receipt_mapping.rs`, `return_mapping.rs`, `supplier_mapping.rs`, `unit_mapping.rs`, `validation.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
