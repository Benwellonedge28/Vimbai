# Batch 147 — Undefined arithmetic and fallback elimination

Fresh complete currencies.rs at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 13388348dddf5744e8a45cab3c223aea784210bc. currency validates normalized codes; decimal_places uses map_or(2); written inherits it; same compares strings only; converted validates both identities and positive rate, preserves same-currency amount. Existing tests do not cover unknown decimal_places or same unknown code. Other source findings below are inherited from earlier batches, not fresh reads.

| FC identifiers | Interface | Evidence | Proposed corrective contract | Acceptance vector (not executed) |
|---|---|---|---|---|
| FC-031, FC-153 | Money::over / Div | Zero denominator returns zero in over; Div delegates unchecked | Checked division returns typed undefined arithmetic; no implicit precision | 5/0 and 0/0 fail; 0/5 succeeds |
| FC-009, FC-153 | ratio_pct | Zero denominator returns zero | Checked ratio with explicit precision | 0/0 fails; 0/5 is zero |
| FC-032, FC-039, FC-153 | from_json / amount_of | f64 fallback zero; null or missing zero | Strict decoding; optional absence separate | missing, null, false and zero distinct |
| FC-157, FC-164, FC-166 | decimal_places / written | Unknown code defaults to two | Resolve validated currency identity before denomination or formatting | unknown code fails; known zero-minor-unit currency succeeds |
| FC-157, FC-166 | same | Text equality without registry validation | Compare resolved identities; lexical comparison only in legacy adapter | same unknown strings cannot establish identity |
| FC-148 | exchange_rate | Malformed values become absent; numeric f64 conversion | Strict optional decoding; positive exact rate | false fails; absent optional is None; zero fails |
| FC-149, FC-160 | FX selection | Historical evidence: missing recorded-time cutoff and input-order ties | Explicit unavailable or ambiguous observation; no fabricated rate | conflicting equal-ranked observations fail |
| FC-144, FC-083 | clock | Historical evidence: clock failure returns zero | Typed clock failure; epoch zero valid | clock failure differs from epoch |
| FC-147 | dates | Historical evidence: invalid components default zero | Validate civil date and offset before conversion | invalid date fails |
| FC-152 | ledger projection | Historical evidence: malformed amount defaults zero | Reject malformed projection input; no ledger authority | invalid amount fails |
| FC-154, FC-019 | normal / finite | Historical evidence: tail cancellation and approximation limitations | Qualified finite result or explicit uncertainty; no silent convergence | nonfinite input fails |
| FC-155, FC-019 | numbers | Historical evidence: nonfinite passthrough and parse fallback | Strict numerical path; legacy presentation isolated | invalid parse fails |

## Propagation and migration

Use existing error owners FC-046 arithmetic, FC-048 conversion, FC-049 representation, FC-050 resource, FC-051 temporal and FC-052 validation. Names and signatures remain proposed until binding. A required value returns Result<T,E>; an optional value returns Result<Option<T>,E>; absence is not failure or zero. Ambiguous observations and policy decisions must retain their distinct evidence. Charge caller budget before work; cancellation and exhaustion cannot report success. Never catch errors and substitute zero or one in authoritative paths. Legacy adapters retain explicit edition and cannot be used for new authoritative calculations until qualified. Do not change existing signatures without consumer inventory, migration and compatibility evidence. Preserve historical committed bytes. Common does not post, retry distributed operations or decide accounting policy.

## Release acceptance

Compile strict interfaces, run listed negative and positive vectors, inspect every call site for fallback suppression, test propagation through Wire and domain consumers, verify historical fixtures and no reverse dependency into Ledger Core. No tests executed in this batch; no closure claimed.
