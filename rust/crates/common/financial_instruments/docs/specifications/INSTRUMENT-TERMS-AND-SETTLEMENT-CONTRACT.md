# Instrument Terms And Settlement Contract

Batch 47 — proposed supplemental design; not implementation evidence.

Repository opening inspected at a8b5ac33941a5a008718c45c6771f0d78de503d3; blob e72ed406ace20b4fbe4012841a8c694b2fe944f4. Full source design comparison pending. Governing specification: PAYOFF-SEMANTICS.md. Existing OVL/CO/DA/FC registers remain controlling.

Inputs: scoped instrument identity, immutable term revision, contract references, quantity, payoff expression, fixing observations and pinned conventions. Outputs: typed payoff or cash-flow candidates, unresolved inputs and reproducibility evidence. No holdings mutation, settlement instruction or accounting classification verdict.

Ticker is an alias, not identity. Contract terms are referenced rather than copied as independently editable obligations. Financial Mathematics owns discounting, interpolation and numerical algorithms; Market Data owns observations; Valuation owns measurement. Payoff evaluation requires compatible dimensions and explicit currency. Missing fixing or unresolved trigger yields unresolved result, not zero. A settlement occurrence may reference a candidate, but partial settlement and finality require authoritative external evidence. Corporate actions create revision or occurrence references rather than rewriting historical terms.

Candidate file responsibilities: existing instrument identity, terms and payoff owners; no competing contract evaluator or market-data cache. Calendar and Units supply conventions; exact arithmetic delegates root.

Acceptance: reused ticker; call at strike gives zero with valid inputs; missing fixing differs from zero; incompatible currency rejects absent explicit conversion; amended coupon historical replay; partial settlement does not imply finality; unsupported payoff fails explicitly.
