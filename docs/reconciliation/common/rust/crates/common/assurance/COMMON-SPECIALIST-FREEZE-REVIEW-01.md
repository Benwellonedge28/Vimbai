# Batch 244 — Foundational specialist freeze review

Status: partial design review; not final freeze or implementation admission. Archive baseline B243. Review of retained ownership sections and specialist specification excerpts; full original repository designs and full semantic review remain pending. No fresh repository read this batch.

## Proposed dispositions
Currency owns identity, denomination and redenomination evidence. Money owns exact arithmetic; FX translation must reuse one arithmetic authority with explicit rate evidence. Named Banking/Accounting roles describe external authority boundaries, not mandatory callers. Any caller may supply qualified evidence. Resolve physical FX ownership through existing candidate register before freeze; no new edge or candidate admitted.
Units owns dimensional algebra, semantic quantity kinds, linear and affine conversion; distinguish absolute values from differences, contextual evidence and incompatible dimensions. No implicit rounding; exact rational intermediates or explicitly bounded approximation.
Calendar owns validated calendar interpretation and edition-pinned replay, not clock acquisition, fiscal policy or scheduling. Explicit ambiguity and resource exhaustion; no silent normalization.
Jurisdiction owns sourced authority and territory claims, effective and knowledge intervals, and conflict-preserving candidate results; no legal conclusion, tax selection or default country. Calendar semantics reused through existing approved boundaries.

## Cross-cutting freeze requirements
Immutable editions, typed missing/ambiguous/conflict outcomes, generic caller-supplied policies, offline replay, exact arithmetic, resource budgets and no reverse domain dependencies. Existing six-decimal journal interchange remains separate from internal precision. Preserve historical migration requirements for retirement only; additive provider readiness is independent under CI-12. Existing references to named domains are ownership descriptions, not consumer allowlists.

## Open decisions
FZ-03 remains open: four specialist groups partially reviewed, twelve not reviewed in this batch; full original specialist designs absent from retained working documents as stated in their headers. Retrieve exact originals before replacement approval. FZ-04 remains open for FX physical ownership, signatures and candidate disposition. FZ-05/06/07 remain open. No implementation gates closed. No Rust tests or changes. Preserve all canonical registers and prerequisite routes byte-for-byte; no new dependency edges.

## Reviewed archive source digest index
- `common/rust/crates/common/calendar/RECONCILIATION-WORKING.md` — `654c3bcb5c8fb5778eafe5fbbd5c662fb5a6d6c4631f00956c0fb18a78375e8a`
- `common/rust/crates/common/currency/RECONCILIATION-WORKING.md` — `d5890fc7f3bd3e4f0fccc56c32777760727215493ab251ce9df54b2209729a7e`
- `common/rust/crates/common/jurisdiction/RECONCILIATION-WORKING.md` — `f435093012e3d8f44dadfb9a254209545bb366376cfce6b1e774c0951ab29db8`
- `common/rust/crates/common/specifications/calendar/TEMPORAL-CONVENTIONS.md` — `a121b2a948fcd9ae913ab189eafc159314589a8cfc4a6280cf94dc5346075e78`
- `common/rust/crates/common/specifications/calendar/TEMPORAL-REPLAY-CONTRACT.md` — `259cb38f04a1e5628c32a37a4326cddb0ca42dff8fff178d7d153ef05a02326a`
- `common/rust/crates/common/specifications/currency/DENOMINATION-HISTORY-CONTRACT.md` — `2e77ec3d5e0b3a9fb912f914da89882582df585d4f98f55ba59901936ee388c0`
- `common/rust/crates/common/specifications/currency/IDENTITY-AND-DENOMINATION.md` — `4d97199774bd80d51aa1d8fce5887a3e1b91154d34bc31d2cf76f8e3c5120471`
- `common/rust/crates/common/specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` — `61d4d29beced4609a14738bc7500ec86d22e80c95a63e024511e7a68398e32c8`
- `common/rust/crates/common/specifications/jurisdiction/AUTHORITY-CLAIM-CONTRACT.md` — `aac8fb124a53072bb15a158fbb77a5ad64bc05c7f6009fc61c44bdfe462131e6`
- `common/rust/crates/common/specifications/units/CONVERSION-EVIDENCE-CONTRACT.md` — `de6b7f0953570a35c50b2c671eaf0d44dde28c2c7d60e003d1fa7b1182540c17`
- `common/rust/crates/common/specifications/units/DIMENSIONAL-ALGEBRA.md` — `91af41e8d3032da0db67a045cd8d7ccfd15935f86071581c84d08ff406646d25`
- `common/rust/crates/common/units/RECONCILIATION-WORKING.md` — `8f97112ba70d3b30e28dedca3b6dcf56cc3fd9de5b47adc1d32b15126981ca3f`
