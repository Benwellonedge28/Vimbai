# Ownership

This file owns the localisation module surface contract for Multimodal `localisation`. The planned target `src/localisation/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at pinned source line 1999.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. Expose only the mapped local interfaces: `bidirectional.rs`, `contrast.rs`, `financial_vocabulary.rs`, `haptic.rs`, `keyboard.rs`, `language_packs.rs`, `languages.rs`, `regional_formats.rs`, `screen_reader.rs`, `scripts.rs`, `sign_language_provider.rs`, `simplified_output.rs`, `symbols.rs`, `translation.rs`, `voice_navigation.rs`. Importing starts neither processing nor financial effects.

Route only explicitly configured display-language and regional-format operations while preserving canonical amount, ISO currency, document revision and original evidence region.

# Integration

```text
authorized original media and declared type
   ↓
localisation module surface
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible localisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Render synthetic approved canonical amount 12.50 USD under a comma-decimal locale and an explicitly configured alternate language; verify display differs, canonical amount and original span are unchanged, and a missing page keeps the localized output explicitly incomplete after a locale change.

Shared acceptance context: Apply [M02](../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
