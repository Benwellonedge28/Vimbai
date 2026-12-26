# Batch 201 — Ledger Core Common source qualification

Baseline: 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Scope: Common design only. Four module files retrieved; lexical evidence is not a resolved call graph. No Rust execution.

| Module under rust/crates/kernel/ledger-core/src | Git blob | Observed references |
|---|---|---|
| analytics.rs | b298b8de2ad222e08d1151b7982ad1ecffc96e92 | 36,38 py_round; 92 dates::days_between(today,date); 594 with_id |
| double_entry.rs | 16c54f9c3e16f6af4c693f9d31a2503030928714 | 12 money::Money; 100 validate_money_lines; 128 validate_exact_lines |
| hash_chain.rs | 3176f6e6d20e469bc2f71647867fa1130d620c0f | 12 sha2 Digest/Sha256; 56 compute_entry_hash; no explicit Common reference observed |
| reversal.rs | 88b7bf2d04fd341db02e9782c07f6d00bb86bd7a | 12 root Money; 20 check_exact_reversal |

## Provider migration requirements (proposed)

- Analytics rounding: preserve legacy f64 rounding including scale handling and tie cases until consumer migration; strict exact arithmetic must be opt-in and independently compared. Lines 46 and 605 use as_f64 with zero fallback; distinguish invalid/missing/out-of-range from genuine zero in a future approved consumer migration. Test signed ties, large values, invalid inputs and historical outputs.
- Dates: preserve argument orientation (today,date), Option failure and signed day differences; test reversed dates, leap days and invalid dates. Do not silently reinterpret intervals.
- with_id: preserve historical output shape and insertion behavior; qualify conflicting and missing identifiers before strict replacement. Do not make Common an identity authority.
- Money: preserve both root and module import paths and type identity. Validate exact large-value debit/credit equality and one-quantum imbalance; do not change journal validation policy in Common. Compare legacy and exact report interfaces separately.
- Hash chain: no migration inferred. Preserve existing kernel SHA-256 framing and historical digests. Common generic hashing may be qualified independently; no replacement or reverse dependency.
- Reversal: verify exact signed amounts, mismatched accounts and nonzero residuals with kernel-owned acceptance tests. Common must not implement reversal state or posting.

## Admission evidence

For each observed interface capture source blob, call location, resolved symbol, target/features, historical fixtures, candidate provider edition, executed Rust commands and log digest. G2/G3/G5/G7 remain open. Source snippets were inspected, not every call or macro expansion; no complete consumer certification. No kernel files modified. Next: Ledger Services child modules.
