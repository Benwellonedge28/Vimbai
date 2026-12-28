# Common specialist freeze review 02 — reference and observation foundations

Batch 245. Proposed freeze dispositions; no implementation admission. Retained archive evidence only; no fresh repository scan. CI-01–12 control consumer independence. Preserve OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 G3 routes unchanged. No new edges or physical package approval.

## Dispositions
- Commodities: identity distinct from grade, lot, instrument and quote; issuer and immutable edition; typed measurable predicates, assay method and uncertainty; wet/dry/purity basis explicit. Delegate quantity arithmetic to Units. For wet mass 1000 kg and wet-basis moisture 12%, dry mass 880 kg; inverse at 100% moisture is undefined. No assumed density or quality. Delivery reference is not fulfillment. Quote basis is not a market observation or valuation. Retain FC-253–267.
- Classification: opaque lexical codes, namespace and edition, multiple-parent acyclic hierarchy, immutable retirement and directional crosswalk evidence. No inferred inverse/transitive equivalence, first-match selection or financial reclassification. Retain FC-208–222. Resolve wording tension between stable concept identity and edition-scoped reference by distinguishing identity from its versioned binding; final types pending.
- Standards: separate publication, adoption, effectiveness, applicability, capability and demonstrated compliance. Preserve issuer, provision, edition, authority and scope; conflicting claims remain explicit. No latest-edition substitution or default compliance. Track content licensing independently. Retain FC-223–237.
- Market Data: immutable observation identity and revisions, explicit effective/publication/receipt cutoff, quote direction, units, provenance and supplied eligibility policy. No hardcoded freshness, parity, source approval or implicit interpolation. Negative prices may be valid by quote convention; FX rates must be positive. Midpoint is derived, not observed. Equal-priority conflicting observations remain ambiguous unless explicit qualified policy resolves them. Distinguish deterministic ordering from semantic conflict resolution. Preserve existing FC anchors; no new ones.

## Shared boundary
Common validates supplied snapshots and semantic evidence; acquisition, storage, trust decisions and business application remain external. Named domains in retained documents are illustrative ownership boundaries, not required consumers. No duplicate registry engine or primitive arithmetic. Independent readiness does not require consumer migration; retirement of legacy interfaces does. Proposed precedence clarification only, not silent amendment of canonical contracts.

## Freeze acceptance
Generic tests: identity collision, edition reuse, ambiguous mapping, cycle, conflicting adoption, late revision, missing offline evidence, incompatible quote basis, invalid moisture, resource exhaustion and input permutation. Existing synthetic reference checks are historical evidence, not executed Rust tests. Full original specialist designs, final signatures, package ownership and cross-reference review remain outstanding. Preliminary specialist coverage 8/16; all G1–G7 open.

## Retained specification digests
- `common/rust/crates/common/specifications/classification/CLASSIFICATION-CROSSWALK-CONTRACT.md` — `cbde9b0afc79e85d60165d1429263fda4d95b0ed038f0ec1f6a8780d13842076`
- `common/rust/crates/common/specifications/classification/SCHEME-SEMANTICS.md` — `2aa507637dd2ba0fddbd5f582ff4f01258bd66d9867a17f64639f12c0a67cda9`
- `common/rust/crates/common/specifications/commodities/REFERENCE-SEMANTICS.md` — `16fe1d18d426ac6c52e02bf483498b2ab62e6526577047d6f78388fd6868d34f`
- `common/rust/crates/common/specifications/market_data/MARKET-OBSERVATION-SELECTION-CONTRACT.md` — `99bde60adf62b0651a38d6aed411b9590c2145328368d30874131ef5a5af9254`
- `common/rust/crates/common/specifications/market_data/OBSERVATION-PROVENANCE.md` — `dcda951e986c6654031e0abf57bbb0139d77ea768987b8449dfce92555aa7ca7`
- `common/rust/crates/common/specifications/standards/EDITION-AND-ADOPTION.md` — `0f6dcc65dce68b6991d9da7bfbfdb4acb5ce7eebb851472682d75dbdcdc02d00`
- `common/rust/crates/common/specifications/standards/STANDARDS-ADOPTION-CONTRACT.md` — `66a054caf0df620b1c071b8336dfe1b197b9977d4158b6fb4bb037ea6ab30322`
