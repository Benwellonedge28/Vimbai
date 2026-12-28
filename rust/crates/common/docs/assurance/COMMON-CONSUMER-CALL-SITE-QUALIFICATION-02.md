# Batch 229 — Store decoding and Costing compatibility
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7.
## Evidence
- rust/crates/adapters/database/src/amounts.rs, blob 9c6bebdd66840bbac5332aa00a9a12ca4c80386f, complete 3934 characters.
- rust/crates/domains/costing/src/basis_apportionment.rs, blob fb63f1a0b27fa15d5789731628611e28a5be899f, remaining offset 12001 through end; B228 inspected preceding content. Tests assert missing basis yields zero share, book-scoped rule creation, and result filtering. Tests read, not executed.
- Candidate kernel/store, adapters/store and crates/store paths absent; actual database path verified. Workspace allocation search remains incomplete.
## Existing contracts and migration obligations
WP02: amount requires string or number; numeric as_f64().unwrap_or(0.0) is lossy and may silently substitute zero. amount_or_zero explicitly permits missing/null; preserve only for optional fields. stored_amount permits missing/null as zero even for required stored evidence; classify callers before tightening. wire returns JSON string using to_fixed(WIRE_AMOUNT_SCALE), constant 6. This rounds values beyond six fractional places; not an unrestricted exact serialization. Preserve wire shape, separate internal precision, specify rounding and reject or explicitly quantify loss at authoritative boundaries. Common Money::from_json and amount_of overlap with adapter decoding but differ in null policy and error type. Reuse checked primitive, adapter translates StoreError and selects field policy; do not migrate storage into Common. No new graph edge.
WP01: Costing apportion calls amount for total and basis, suppresses all basis decoding errors as zero, then sums original weights while allocator clamps negatives. Preserve missing-basis compatibility where approved; reject malformed basis, apply one explicit weight policy consistently to proportions and allocation. Zero total basis remains unapportioned. Six-place stored results must conserve the approved quantized total, with any quantization difference explicit. No record creation on rejected inputs. Do not duplicate allocation.
## Acceptance fixtures (not executed)
- Decimal string 9007199254740993.000001 retains digits; legacy numeric path must not claim exactness. Test integer 9007199254740993 and numeric conversion failure.
- Required absent/null/boolean/malformed string rejected; optional absent/null zero only with declared policy; malformed optional rejected.
- Missing required persisted total is an error or quarantined evidence, never silently authoritative zero; migrate historical optional fields explicitly.
- wire 1.2345678 has documented six-place rounding; 1.234567 stays unchanged; exact internal value remains intact.
- Costing missing basis retains zero share, malformed basis rejected; mixed-sign weights consistently rejected or normalized by approved policy; all-zero basis leaves total unapportioned.
- 0.000002 across three equal weights terminates and conserves; negative mirror; stable ties; rejected inputs produce no write; book scope and filtering regression.
## Admission
Proposed compatibility requirements only. No Rust execution, source edits, new contracts or dependency edges. Preserve 487 contracts and 126 routes; Accounting independent, Ledger Core unchanged. G1–G7 and E1–E6 open. Next qualify further allocation/division consumers and adapter caller field policies; no workspace completeness claim.
