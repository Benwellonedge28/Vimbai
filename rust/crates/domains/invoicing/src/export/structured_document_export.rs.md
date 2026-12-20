<!-- Invoicing structured document export contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the structured document export contract for Invoicing `export`. The planned target `src/export/structured_document_export.rs` appears in the pinned master at source line 2001.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Qualify audience, document edition and protected fields. Format validation, generation, dispatch, acknowledged receipt and acceptance are independent; no actual submissions or communications. Use approved verification providers, never infer acceptance from format or integrity. Carry structured document export with the exact named export record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified issued document and versioned mapping policy
   ↓
Invoicing structured document export contract
   ↓
reviewed format, delivery and evidence outcomes
~~~

# Scalability

No semantic limit is imposed on eligible structured document export work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DeliveryUnverified`, `MappingUnsupported`, `AuthorityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `Edition`, `FormatEdition`, `AudienceRef`, `SourceEvidence`, `IntegrityStatus`, `ProviderReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A structurally valid invoice is rendered but dispatch evidence is absent. Keep Generated rather than Delivered; imported copies cannot create new issued invoice numbers. Verify the structured document export result tracks its own scoped evidence; an unavailable owner result stays unresolved.
