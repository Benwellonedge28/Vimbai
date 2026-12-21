<!-- Suppliers; planned design only, no implementation claimed. -->

# Ownership

This file owns the suppliers module public surface, including approved_supplier.rs, preferred_supplier.rs, supplier_capabilities.rs, supplier_classification.rs, supplier_contacts.rs, supplier_locations.rs, supplier_offerings.rs, supplier_reference.rs. The pinned owner design declares `src/suppliers/mod.rs` at line 836.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Keep sealed submission contents private until expressly qualified opening, then keep criteria version and independent review evidence. Bid, ranking, approved award and accepted agreement are separate; signals cannot select a supplier or execute award automatically. Expose the mapped child interfaces: `approved_supplier.rs`, `preferred_supplier.rs`, `relationships/`, `supplier_capabilities.rs`, `supplier_classification.rs`, `supplier_contacts.rs`, `supplier_locations.rs`, `supplier_offerings.rs`, `supplier_reference.rs`, `supplier_registration.rs`, `supplier_reinstatement.rs`, `supplier_relationship.rs`, `supplier_status.rs`, `supplier_suspension.rs`, `supplier_terms.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
qualified supplier records and approved sourcing rules
   ↓
Suppliers
   ↓
independent evaluation and award review
~~~

# Scalability

No semantic limit is imposed on eligible suppliers module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubmissionClosed`, `OpeningDenied`, `ReviewUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SupplierId`, `TenderId`, `CriteriaEdition`, `SubmissionRef`, `Window`, `ReviewRole`, `DecisionRevision`, `AwardStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two qualified submissions have equal score and no approved tie rule. Store both and return review required; an unauthorized or prematurely timed reader sees no bid values. For suppliers, run the following synthetic assertion without contacting real owners or providers: Run an isolated use-site check importing the documented surface for approved_supplier.rs, preferred_supplier.rs, supplier_capabilities.rs, supplier_classification.rs, supplier_contacts.rs, supplier_locations.rs, supplier_offerings.rs, supplier_reference.rs. The module import alone must leave owner records and effect counts unchanged. Run the explicit archived-case call through its typed boundary and verify no silent substitution of missing owner evidence.
