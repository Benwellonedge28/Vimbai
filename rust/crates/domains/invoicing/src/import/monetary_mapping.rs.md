<!-- Invoicing monetary mapping contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the monetary mapping contract for Invoicing `import`. The planned target `src/import/monetary_mapping.rs` appears in the pinned master at source line 1973.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Qualify audience, document edition and protected fields. Format validation, generation, dispatch, acknowledged receipt and acceptance are independent; no actual submissions or communications. Use approved verification providers, never infer acceptance from format or integrity. Map monetary mapping by explicit qualified edition and preserve original evidence; unknown context prevents cutover rather than selecting a default.

# Integration

~~~text
qualified issued document and versioned mapping policy
   ↓
Invoicing monetary mapping contract
   ↓
reviewed format, delivery and evidence outcomes
~~~

# Scalability

No semantic limit is imposed on eligible monetary mapping work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DeliveryUnverified`, `MappingUnsupported`, `AuthorityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `Edition`, `FormatEdition`, `AudienceRef`, `SourceEvidence`, `IntegrityStatus`, `ProviderReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A structurally valid invoice is rendered but dispatch evidence is absent. Keep Generated rather than Delivered; imported copies cannot create new issued invoice numbers. Verify the monetary mapping result tracks its own scoped evidence; an unavailable owner result stays unresolved.
