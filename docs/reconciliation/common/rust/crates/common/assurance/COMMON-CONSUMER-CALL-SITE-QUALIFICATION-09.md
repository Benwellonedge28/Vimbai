# Batch 236 — Cross-consumer decoder qualification

Design only. Baseline Benwellonedge28/Vimbai at 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Common architecture frozen; Accounting independent; Ledger Core unchanged. No new edges or canonical contracts.

## Evidence
- adapters/database/src/read.rs blob 61bd5cec5ca0764d827818e956d5c4b5fbe44e42: offset 9001 to end (9287 characters total), completing prior inspection. Tail tests optional missing zero and required decimal string 10.5 rendered 10.50.
- adapters/database/src/amounts.rs blob 9c6bebdd66840bbac5332aa00a9a12ca4c80386f: full 3934 characters reread. Required and stored numeric paths use as_f64 with zero fallback; strings parse directly. Optional missing/null zero; stored missing/null zero; wire to_fixed(6). Existing long-string test checks to_fixed(2), not actual wire.

## Proposed migration specification (not admitted)
1. Decode retained numeric tokens directly using checked Common primitives; do not claim recovery of digits lost upstream. Adapter translates errors, owns field selection and storage policy. Preserve six-place wire separately from internal precision.
2. Required fields reject absent/null/malformed; optional zero only when explicitly approved; historical missing evidence remains distinguishable. decimal currently defaults unsupported types and empty strings; amounts currently maps unsupported elements to zero and numbers through f64. Reject malformed collection atomically before persistence; preserve explicit empty-list policy.
3. whole currently casts u64 to u32 unchecked: 4294967296 becomes 0, 4294967297 becomes 1. Introduce checked conversion and versioned caller migration; do not change legacy signatures silently. whole_signed already checks integer range. Distinguish missing, invalid, overflow and genuine zero. number is legacy f64; do not use for exact monetary values; finite validation required for approximate consumers.
4. journal_amount parses retained number text; preserve this path's precision and approved missing/null policy. No Accounting redesign or ledger authority changes.
5. Costing seven division candidates remain source-inspected, not compiled. Route quantity, denominator, percentage and undefined-result decisions to Costing; adapter owns transport errors, Common owns arithmetic. Preserve historical records and legacy wire versions; do not reinterpret ambiguous zero without evidence.

## Acceptance cases (not executed)
- Numeric and string 9007199254740993 where token retained; long decimal string 12345678901234567890.55; actual wire output 12345678901234567890.550000; precision beyond six places explicitly quantized only at approved boundary.
- u32 max, max+1, max+2, negative, fractional, malformed and missing; numeric/string parity under approved syntax; no truncation.
- Required/optional/stored fields with missing, null, empty, bool, object, malformed string and explicit zero; mixed collection invalid element yields error with index and no partial write.
- Legacy golden fixtures and versioned migration, book isolation, no writes on invalid input, resource limits and deterministic replay. Verify decoder feature configuration and actual upstream token retention before admission.

## Status
No Rust tests, source edits, new dependency edges, or gate closures. Workspace-wide decoder call-site inventory remains incomplete; next scope targeted non-Accounting consumer discovery and compatibility classification. Existing 487 canonical contracts and 126 routes are not amended. G1–G7 remain open.
