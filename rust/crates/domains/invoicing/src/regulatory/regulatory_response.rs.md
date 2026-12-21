# Ownership

This file owns the regulatory response contract for Invoicing `regulatory`. The planned target `src/regulatory/regulatory_response.rs` appears in the [pinned master](../../INVOICING-DESIGN.md) at pinned source line 1400.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Qualify audience, document edition and protected fields. Format validation, generation, dispatch, acknowledged receipt and acceptance are independent; no actual submissions or communications. Use approved verification providers, never infer acceptance from format or integrity. Carry regulatory response with the exact named regulatory record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

Preserve received, validated, accepted or rejected regulatory statuses as typed owner facts with exact submission references.

# Integration

```text
qualified issued document and versioned mapping policy
   ↓
regulatory response
   ↓
reviewed format, delivery and evidence outcomes
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible regulatory response work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DeliveryUnverified`, `MappingUnsupported`, `AuthorityDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `InvoiceId`, `Edition`, `FormatEdition`, `AudienceRef`, `SourceEvidence`, `IntegrityStatus`, `ProviderReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Acknowledgment for S1 may be recorded as received; accepted status for S2 cannot qualify S1. Unknown response does not imply acceptance or retry with a new reference.

Shared acceptance context: Apply [Q](../../INVOICING-ACCEPTANCE-159.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
