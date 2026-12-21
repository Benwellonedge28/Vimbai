<!-- Compliance Evidence evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the compliance evidence contract for Invoicing `regulatory`. The pinned owner design declares `src/regulatory/compliance_evidence.rs` at line 1402.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Qualify audience, document edition and protected fields. Format validation, generation, dispatch, acknowledged receipt and acceptance are independent; no actual submissions or communications. Use approved verification providers, never infer acceptance from format or integrity. Compliance evidence carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

# Integration

~~~text
qualified issued document and versioned mapping policy
   ↓
Compliance Evidence evidence shape
   ↓
reviewed format, delivery and evidence outcomes
~~~

# Scalability

No semantic limit is imposed on eligible compliance evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DeliveryUnverified`, `MappingUnsupported`, `AuthorityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `Edition`, `FormatEdition`, `AudienceRef`, `SourceEvidence`, `IntegrityStatus`, `ProviderReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A structurally valid invoice is rendered but dispatch evidence is absent. Keep Generated rather than Delivered; imported copies cannot create new issued invoice numbers. Independently at this leaf, exercise the declared output fields: Keep the qualified SourceEvidence for edition A. When edition B is staged but has no independent source result, return B as unqualified in IntegrityStatus; matching displayed values do not move the old evidence to B. Observe no owner write.
