# Ownership

This file owns the thermal contract for Multimodal `resource_management/energy`. The planned target `src/resource_management/energy/thermal.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 2193.

Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 2193; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. For thermal, bind the resource management / energy record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

Reconciliation rule: A thermal-resource observation is descriptive metadata for a local document processing resource and not evidence of recognition outcome.

# Integration

```text
authorized original media and declared type
   ↓
thermal
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible thermal work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic resource temperature observation 45 degrees with no field extraction result; expose observation and unresolved result separately.

Apply [M02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
