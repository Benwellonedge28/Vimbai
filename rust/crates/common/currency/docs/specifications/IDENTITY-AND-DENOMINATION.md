# Currency identity and denomination

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

A currency identity is an opaque stable reference, not an ISO code. A registry edition binds identity, issuer reference, aliases, validity intervals and provenance. Resolve aliases using the requested effective date and edition; zero matches is unresolved, multiple matches is ambiguous. Historical, non-ISO, commodity-linked and future currencies are admissible with explicit evidence, not invented registry entries.

Denomination edges express positive rational ratios between units of the same currency. A closed conversion cycle must multiply to one. Nondecimal subdivisions are permitted; settlement quantum is separate versioned policy, never an internal Money scale. A rate r is target units per source unit, so y=x*r. Inversion requires explicit reciprocal and orientation evidence. Redenomination is a dated transition between identities, not an edit to historical amounts. Retain the original amount, identity, rate, edition and resulting amount. Quantization produces q and residual y-q; exact rational intermediates remain available.

Market Data owns observations; Banking owns approved rate selection; Accounting owns recognition; ledger-core owns journal invariants. Currency validates evidence shape, not legal authenticity or financial authorization. Unknown identities, contradictory denomination cycles, nonpositive rates and missing policy fail explicitly. Registry snapshots must be immutable and usable offline; updates are new editions, never in-place historical changes.

Conformance: reuse a code across two disjoint validity intervals; resolve each independently and reject an undated ambiguous query. Test 12 subdivisions per major unit, 1000:1 redenomination, directed rate 2 and explicit inverse 1/2, and conversion 1/3 with residual 1/300 at quantum 0.01. Preserve arbitrary decimal scale and reject silent rounding. Existing six-decimal journal interchange remains separate.


## Batch 67 — Reference lifecycle reconciliation

Currency editions pin denomination and minor-unit rules; unknown codes cannot silently acquire default precision in authoritative paths.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


## Batch 105 — Currency and dimensional semantics

See `common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md`. FC-157–178 individually refined; exact conversion, edition identity, explicit quantum, contextual evidence and shared allocation required. Reference algebra checks passed; no Rust conformance or status promotion.
