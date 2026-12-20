<!-- Src E Invoicing Formats module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named formats module interfaces, including `cii_binding.rs`, `custom_format.rs`, `edifact_binding.rs`, `factur_x_binding.rs`, `peppol_binding.rs`, `ubl_binding.rs`. The pinned owner design declares `src/e_invoicing/formats/mod.rs` at line 1420.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Qualify audience, document edition and protected fields. Format validation, generation, dispatch, acknowledged receipt and acceptance are independent; no actual submissions or communications. Use approved verification providers, never infer acceptance from format or integrity. Expose declared child interfaces: `cii_binding.rs`, `custom_format.rs`, `edifact_binding.rs`, `factur_x_binding.rs`, `peppol_binding.rs`, `ubl_binding.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `cii_binding.rs`, `custom_format.rs`, `edifact_binding.rs`, `factur_x_binding.rs`, `peppol_binding.rs`, `ubl_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified issued document and versioned mapping policy
   ↓
Src E Invoicing Formats module boundary
   ↓
reviewed format, delivery and evidence outcomes
~~~

# Scalability

No semantic limit is imposed on eligible e invoicing / formats module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DeliveryUnverified`, `MappingUnsupported`, `AuthorityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `Edition`, `FormatEdition`, `AudienceRef`, `SourceEvidence`, `IntegrityStatus`, `ProviderReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A structurally valid invoice is rendered but dispatch evidence is absent. Keep Generated rather than Delivered; imported copies cannot create new issued invoice numbers. In a synthetic composition fixture, import each previously qualified child (`cii_binding.rs`, `custom_format.rs`, `edifact_binding.rs`, `factur_x_binding.rs`, `peppol_binding.rs`, `ubl_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
