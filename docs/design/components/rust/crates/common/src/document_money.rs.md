# Document valuation — document_money.rs

Status: D2 candidate; unclaimed local design; proposed interfaces, not implemented.
Source: rust/crates/common/src/document_money.rs
Commit: 0801fdb6807c99f985a6a8ace878cf9de42345c6
Blob: fabb46fc940676e3b61a220314d82361ecbcc5a0
Inspection: complete source.

## Source assessment
`exchange_rate(currency, Option<&Value>)` maps absent/null/empty text to None, converts numeric values through f64 and maps unsupported types to empty text. Positive rates only; error rendering rounds to six places and trims zeros. `named_currency` maps nonstrings to empty and uppercases text. No explicit target unit, quote provenance or effective instant is carried by these helpers.
## Proposed contract
Own document monetary input validation, not registry, rate sourcing, posting or permission enforcement. Define ParsedField<T> = Missing | ExplicitNull | Present(T); malformed values return FieldError(path, code). Parse document unit through currencies.rs.md and exact decimal rate through money.rs.md. Reject booleans, arrays, objects and blank strings in strict mode; compatibility handling must be versioned and recorded. A document valuation request contains source UnitId, target UnitId, exact amount, effective date, optional quote reference or explicit authorized manual rate. Resolve both units against pinned registry revision. A rate must be positive, finite, direction-bound and valid for effective date; no implicit inversion or default rate. Same-unit documents require identity valuation. Missing foreign-unit rate produces PendingValuation, not a postable receipt. Return validated valuation with original amount, exact rate, provenance, exact product, rounded amount, residual, policy and registry revisions. Persist with posting atomically under verified Book authority. Corrections are new linked events, not overwrites.
## Integration and migration
FX owns quote selection; common Money owns arithmetic; ledger owns posting and audit. Review actual callers and wire schema before replacing legacy functions. Legacy floats are marked precision-unverified; recover original decimal lexeme if available, otherwise require review for material postings. Never claim recovered digits. Preserve absent/null distinctions until schema policy resolves them. No remote lookup required when valid local evidence exists. Use bounded input and arithmetic budgets, sanitized errors, no cross-Book quote access without authorization. Failure leaves draft intact; retry uses same operation digest and pinned quote or explicit revaluation.
## Acceptance criteria
1. Boolean rate is invalid, not absent.
2. Blank rate is rejected in strict mode.
3. Large decimal string preserves every digit.
4. Zero and negative rates are refused.
5. Foreign-unit missing rate cannot post.
6. Reversed quote direction is rejected.
7. Same-unit valuation preserves exact source evidence.
8. Offline valuation reproduces pinned evidence.
9. Retry cannot create duplicate posting.
10. Legacy float provenance remains visible to authorized reviewers.

## Freeze gate
Resolve nested instructions, actual consumers, shared contracts and acceptance evidence before D4; explicit digest approval before D5. No runtime verification claimed.
