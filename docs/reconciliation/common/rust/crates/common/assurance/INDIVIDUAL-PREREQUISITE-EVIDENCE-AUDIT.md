# Individual prerequisite evidence audit — Batch 96

All 187 incomplete contracts and 312 remaining anchors individually enumerated below. Structural checks validate consumer and provider paths against the 487 canonical contracts; they do not establish implementation. Existing PB and OR registers remain normative proposals.

Fresh pinned source: `rust/crates/common/src/lib.rs`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `73ad8040a697df04af553b24bb660f5b624d1a4a`. Twelve legacy modules and Money/MoneyError/service_id reexports observed. FC-156 remains open: target modules not declared in inspected root. Compatibility exports must not be removed before consumer verification.

## Individual evidence gates
| Consumer | Original classified anchor | Remaining qualification |
|---|---|---|
| FC-042 | numeric representation → provider candidate: FC-001 src/numeric/decimal/representation.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-043 | version representation → provider candidate: FC-058 src/primitives/versions/representation.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-069 | numeric/decimal arithmetic → provider candidate: FC-004 src/numeric/decimal/arithmetic.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-073 | primitives/sequences → provider candidate: FC-138 src/primitives/sequences/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-077 | numeric representation → provider candidate: FC-001 src/numeric/decimal/representation.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-080 | civil_date → provider candidate: FC-075 src/temporal/civil_date.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-081 | duration → provider candidate: FC-077 src/temporal/duration.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-104 | canonical owner → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-114 | sha256 → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-116 | base64 → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-144 | temporal/clocks → provider candidate: FC-141 src/temporal/clocks/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-145 | currency → provider candidate: FC-167 src/currency/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-146 | currency → provider candidate: FC-167 src/currency/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-147 | temporal → provider candidate: FC-142 src/temporal/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-147 | calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-149 | currency → provider candidate: FC-167 src/currency/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-149 | monetary → provider candidate: FC-125 src/monetary/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-150 | cryptography → provider candidate: FC-115 src/cryptography/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-151 | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-152 | primitives → provider candidate: FC-136 src/primitives/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-152 | ledger-core external owner → external boundary: Ledger Core; no Common import permitted | Require typed external evidence; no Common-to-ledger import. |
| FC-154 | encoding → provider candidate: FC-118 src/encoding/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-154 | validation → provider candidate: FC-143 src/validation/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-156 | All qualified direct modules → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-160 | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-161 | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-162 | numeric/rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-162 | monetary/conversion → provider candidate: FC-124 src/monetary/conversion/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-164 | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-166 | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-166 | temporal → provider candidate: FC-142 src/temporal/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-168 | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-169 | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-170 | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-172 | numeric/integer → provider candidate: FC-131 src/numeric/integer/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-172 | primitives → provider candidate: FC-136 src/primitives/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-175 | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-177 | monetary/allocation or shared numeric allocation after qualification → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-180 | primitives/identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-180 | temporal → provider candidate: FC-142 src/temporal/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-186 | numeric/fractions → provider candidate: FC-130 src/numeric/fractions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-199 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-205 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-206 | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-221 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-221 | versions → provider candidate: FC-140 src/primitives/versions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-226 | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-227 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-241 | currency registry → provider candidate: FC-166 src/currency/identity/registry.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-243 | calendar civil validation → provider candidate: FC-183 src/calendar/civil/validation.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-244 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-247 | Common numeric rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-249 | Common decimal parsing → provider candidate: FC-002 src/numeric/decimal/parsing.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-254 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-254 | temporal → provider candidate: FC-142 src/temporal/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-256 | Units → provider candidate: FC-176 src/units/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-260 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-264 | Units → provider candidate: FC-176 src/units/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-266 | Units → provider candidate: FC-176 src/units/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-266 | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-271 | Common cryptography → provider candidate: FC-115 src/cryptography/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-273 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-273 | versions → provider candidate: FC-140 src/primitives/versions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-275 | Common Money → provider candidate: FC-125 src/monetary/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-275 | Units → provider candidate: FC-176 src/units/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-279 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-280 | Classification → provider candidate: FC-220 src/classification/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-285 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-287 | Contracts → provider candidate: FC-274 src/contracts/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-287 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-287 | Common Money → provider candidate: FC-125 src/monetary/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-288 | Contracts → provider candidate: FC-274 src/contracts/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-289 | Contracts → provider candidate: FC-274 src/contracts/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-289 | Common Money → provider candidate: FC-125 src/monetary/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-290 | Contracts → provider candidate: FC-274 src/contracts/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-290 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-290 | Financial Mathematics → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-291 | Contracts → provider candidate: FC-274 src/contracts/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-291 | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-292 | Contracts → provider candidate: FC-274 src/contracts/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-297 | Common cryptography → provider candidate: FC-115 src/cryptography/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-299 | Units → provider candidate: FC-176 src/units/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-301 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-305 | Classification → provider candidate: FC-220 src/classification/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-308 | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-310 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-310 | Common Money → provider candidate: FC-125 src/monetary/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-311 | Common numeric interpolation → provider candidate: FC-021 src/numeric/approximation/interpolation.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-314 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-314 | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-317 | Common rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-317 | monetary conversion → provider candidate: FC-124 src/monetary/conversion/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-318 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-318 | Common Money → provider candidate: FC-125 src/monetary/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-320 | Common numerical approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-322 | Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-324 | Common transcendental algorithms → provider candidate: FC-023 src/numeric/approximation/transcendental.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-327 | Common accumulation → provider candidate: FC-111 src/accumulation/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-329 | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-329 | accumulation → provider candidate: FC-111 src/accumulation/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-330 | Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-331 | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-334 | Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-336 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-339 | Common rational arithmetic → provider candidate: FC-008 src/numeric/fractions/rational.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-341 | Common comparison → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-341 | interpolation → provider candidate: FC-021 src/numeric/approximation/interpolation.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-343 | Common integers → provider candidate: FC-131 src/numeric/integer/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-343 | distributions → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-344 | distributions → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-344 | Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-346 | Financial Mathematics → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-348 | Common versions → provider candidate: FC-140 src/primitives/versions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-348 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-350 | Contracts → provider candidate: FC-274 src/contracts/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-350 | Common Money → provider candidate: FC-125 src/monetary/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-352 | Statistics → provider candidate: FC-337 src/statistics/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-355 | Statistics weights → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-362 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-366 | Common encoding → provider candidate: FC-118 src/encoding/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-366 | digests → provider candidate: FC-113 src/cryptography/digest/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-367 | Currency → provider candidate: FC-167 src/currency/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-370 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-370 | Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-372 | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-372 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-376 | Currency → provider candidate: FC-167 src/currency/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-376 | Units → provider candidate: FC-176 src/units/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-376 | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-381 | Common Money → provider candidate: FC-125 src/monetary/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-381 | Units → provider candidate: FC-176 src/units/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-382 | Financial Mathematics → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-383 | Market Data → provider candidate: FC-369 src/market_data/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-386 | Common encoding → provider candidate: FC-118 src/encoding/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-387 | Market Data → provider candidate: FC-369 src/market_data/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-387 | Currency → provider candidate: FC-167 src/currency/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-387 | Units → provider candidate: FC-176 src/units/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-387 | Calendar → provider candidate: FC-190 src/calendar/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-389 | Standards → provider candidate: FC-229 src/standards/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-391 | Standards → provider candidate: FC-229 src/standards/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-393 | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-393 | versions → provider candidate: FC-140 src/primitives/versions/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-393 | Standards → provider candidate: FC-229 src/standards/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-396 | Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-396 | Financial Mathematics → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-396 | Statistics → provider candidate: FC-337 src/statistics/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-398 | Common monetary → provider candidate: FC-125 src/monetary/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-398 | rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-400 | Financial Mathematics → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-400 | Statistics → provider candidate: FC-337 src/statistics/mod.rs | Confirm exported signature, semantic counterexample, features and consumer compile; no edge admitted. |
| FC-401 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-401 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-402 | ADR-001/003 → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-402 | R1 → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-403 | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | Archive path present; clause/version binding pending. |
| FC-403 | qualified accumulation interfaces → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-404 | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | Archive path present; clause/version binding pending. |
| FC-404 | qualified allocation interfaces → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-405 | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | Archive path present; clause/version binding pending. |
| FC-405 | qualified encoding interfaces → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-406 | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | Archive path present; clause/version binding pending. |
| FC-406 | qualified hashing interfaces → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-407 | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | Archive path present; clause/version binding pending. |
| FC-407 | qualified identifiers interfaces → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-408 | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | Archive path present; clause/version binding pending. |
| FC-408 | qualified monetary interfaces → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-409 | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | Archive path present; clause/version binding pending. |
| FC-409 | qualified numerical interfaces → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-410 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-410 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-412 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-412 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-413 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-413 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-414 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-414 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-415 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-415 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-416 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-416 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-417 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-417 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-418 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-418 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-420 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-420 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-421 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-421 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-422 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-422 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-423 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-423 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-424 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-424 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-425 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-425 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-427 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-427 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-429 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-429 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-430 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-430 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-431 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-431 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-432 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-432 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-433 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-433 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-434 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-434 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-435 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-435 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-436 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-436 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-439 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-439 | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-440 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-440 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-441 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-441 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-442 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-442 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-443 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-443 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-444 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-444 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-445 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-445 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-446 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-446 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-447 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-447 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-448 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-448 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-449 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-449 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-450 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-450 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-451 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-451 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-452 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-452 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-453 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-453 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-454 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-454 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-455 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-455 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-456 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-456 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-457 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-457 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-458 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-458 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-459 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-459 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-460 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-460 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-461 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-461 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-462 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-462 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-463 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-463 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-464 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-464 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-465 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-465 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-466 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-466 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-467 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-467 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-468 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-468 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-469 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-469 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-470 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-470 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-471 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-471 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-472 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-472 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-473 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-473 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-474 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-474 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-475 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-475 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-476 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-476 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-477 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-477 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-478 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-478 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-479 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-479 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-480 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-480 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-481 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-481 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-482 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-482 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-483 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-483 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-484 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-484 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-485 | Common ownership register → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-485 | applicable FC contracts → owner review: Exact interface or artifact binding required | Approve explicit ownership disposition and exact interface or artifact; no inferred import. |
| FC-486 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-486 | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |
| FC-487 | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | Archive path present; clause/version binding pending. |
| FC-487 | tests/specialists.rs → verification artifact candidate: FC-438 tests/specialists.rs | Confirm fixture/test implementation, expected invariant and execution result; not a production import. |

## Register links
| Consumer | Proposed provider bindings | Ownership dispositions |
|---|---|---|
| FC-042 | PB-001 → FC-001 | — |
| FC-043 | PB-002 → FC-058 | — |
| FC-069 | PB-003 → FC-004 | — |
| FC-073 | PB-004 → FC-138 | — |
| FC-077 | PB-005 → FC-001 | — |
| FC-080 | PB-006 → FC-075 | — |
| FC-081 | PB-007 → FC-077 | — |
| FC-104 | — | OR-001 |
| FC-114 | — | OR-002 |
| FC-116 | — | OR-003 |
| FC-144 | PB-008 → FC-141 | — |
| FC-145 | PB-009 → FC-167 | — |
| FC-146 | PB-010 → FC-167 | — |
| FC-147 | PB-011 → FC-142, PB-012 → FC-190 | — |
| FC-149 | PB-013 → FC-167, PB-014 → FC-125 | — |
| FC-150 | PB-015 → FC-115 | — |
| FC-151 | PB-016 → FC-135 | — |
| FC-152 | PB-017 → FC-136 | — |
| FC-154 | PB-018 → FC-118, PB-019 → FC-143 | — |
| FC-156 | — | OR-004 |
| FC-160 | PB-020 → FC-130 | — |
| FC-161 | PB-021 → FC-130 | — |
| FC-162 | PB-022 → FC-134, PB-023 → FC-124 | — |
| FC-164 | PB-024 → FC-130 | — |
| FC-166 | PB-025 → FC-135, PB-026 → FC-142 | — |
| FC-168 | PB-027 → FC-130 | — |
| FC-169 | PB-028 → FC-130 | — |
| FC-170 | PB-029 → FC-130 | — |
| FC-172 | PB-030 → FC-131, PB-031 → FC-136 | — |
| FC-175 | PB-032 → FC-135 | — |
| FC-177 | — | OR-005 |
| FC-180 | PB-033 → FC-135, PB-034 → FC-142 | — |
| FC-186 | PB-035 → FC-130 | — |
| FC-199 | PB-036 → FC-135 | — |
| FC-205 | PB-037 → FC-135 | — |
| FC-206 | PB-038 → FC-142 | — |
| FC-221 | PB-039 → FC-135, PB-040 → FC-140 | — |
| FC-226 | PB-041 → FC-142 | — |
| FC-227 | PB-042 → FC-135 | — |
| FC-241 | PB-043 → FC-166 | — |
| FC-243 | PB-044 → FC-183 | — |
| FC-244 | PB-045 → FC-135 | — |
| FC-247 | PB-046 → FC-134 | — |
| FC-249 | PB-047 → FC-002 | — |
| FC-254 | PB-048 → FC-135, PB-049 → FC-142 | — |
| FC-256 | PB-050 → FC-176 | — |
| FC-260 | PB-051 → FC-135 | — |
| FC-264 | PB-052 → FC-176 | — |
| FC-266 | PB-053 → FC-176, PB-054 → FC-132 | — |
| FC-271 | PB-055 → FC-115 | — |
| FC-273 | PB-056 → FC-135, PB-057 → FC-140 | — |
| FC-275 | PB-058 → FC-125, PB-059 → FC-176 | — |
| FC-279 | PB-060 → FC-190 | — |
| FC-280 | PB-061 → FC-220 | — |
| FC-285 | PB-062 → FC-135 | — |
| FC-287 | PB-063 → FC-274, PB-064 → FC-190, PB-065 → FC-125 | — |
| FC-288 | PB-066 → FC-274 | — |
| FC-289 | PB-067 → FC-274, PB-068 → FC-125 | — |
| FC-290 | PB-069 → FC-274, PB-070 → FC-190 | OR-006 |
| FC-291 | PB-071 → FC-274, PB-072 → FC-132 | — |
| FC-292 | PB-073 → FC-274 | — |
| FC-297 | PB-074 → FC-115 | — |
| FC-299 | PB-075 → FC-176 | — |
| FC-301 | PB-076 → FC-135 | — |
| FC-305 | PB-077 → FC-220 | — |
| FC-308 | PB-078 → FC-142 | — |
| FC-310 | PB-079 → FC-190, PB-080 → FC-125 | — |
| FC-311 | PB-081 → FC-021 | — |
| FC-314 | PB-082 → FC-190, PB-083 → FC-132 | — |
| FC-317 | PB-084 → FC-134, PB-085 → FC-124 | — |
| FC-318 | PB-086 → FC-190, PB-087 → FC-125 | — |
| FC-320 | PB-088 → FC-128 | — |
| FC-322 | PB-089 → FC-022 | — |
| FC-324 | PB-090 → FC-023 | — |
| FC-327 | PB-091 → FC-111 | — |
| FC-329 | PB-092 → FC-008, PB-093 → FC-111 | — |
| FC-330 | PB-094 → FC-128 | — |
| FC-331 | PB-095 → FC-008 | — |
| FC-334 | PB-096 → FC-022 | — |
| FC-336 | PB-097 → FC-190 | — |
| FC-339 | PB-098 → FC-008 | — |
| FC-341 | PB-099 → FC-021 | OR-007 |
| FC-343 | PB-100 → FC-131 | OR-008 |
| FC-344 | PB-101 → FC-128 | OR-009 |
| FC-346 | — | OR-010 |
| FC-348 | PB-102 → FC-140, PB-103 → FC-190 | — |
| FC-350 | PB-104 → FC-274, PB-105 → FC-125 | — |
| FC-352 | PB-106 → FC-337 | — |
| FC-355 | — | OR-011 |
| FC-362 | PB-107 → FC-190 | — |
| FC-366 | PB-108 → FC-118, PB-109 → FC-113 | — |
| FC-367 | PB-110 → FC-167 | — |
| FC-370 | PB-111 → FC-135, PB-112 → FC-286 | — |
| FC-372 | PB-113 → FC-142, PB-114 → FC-190 | — |
| FC-376 | PB-115 → FC-167, PB-116 → FC-176, PB-117 → FC-132 | — |
| FC-381 | PB-118 → FC-125, PB-119 → FC-176 | — |
| FC-382 | — | OR-012 |
| FC-383 | PB-120 → FC-369 | — |
| FC-386 | PB-121 → FC-118 | — |
| FC-387 | PB-122 → FC-369, PB-123 → FC-167, PB-124 → FC-176, PB-125 → FC-190 | — |
| FC-389 | PB-126 → FC-229 | — |
| FC-391 | PB-127 → FC-229 | — |
| FC-393 | PB-128 → FC-135, PB-129 → FC-140, PB-130 → FC-229 | — |
| FC-396 | PB-131 → FC-286, PB-132 → FC-337 | OR-013 |
| FC-398 | PB-133 → FC-125, PB-134 → FC-134 | — |
| FC-400 | PB-135 → FC-337 | OR-014 |
| FC-401 | — | OR-015, OR-016 |
| FC-402 | — | OR-017, OR-018 |
| FC-403 | — | OR-019 |
| FC-404 | — | OR-020 |
| FC-405 | — | OR-021 |
| FC-406 | — | OR-022 |
| FC-407 | — | OR-023 |
| FC-408 | — | OR-024 |
| FC-409 | — | OR-025 |
| FC-410 | — | OR-026, OR-027 |
| FC-412 | — | OR-028, OR-029 |
| FC-413 | — | OR-030, OR-031 |
| FC-414 | — | OR-032, OR-033 |
| FC-415 | — | OR-034, OR-035 |
| FC-416 | — | — |
| FC-417 | — | — |
| FC-418 | — | — |
| FC-420 | — | — |
| FC-421 | — | — |
| FC-422 | — | — |
| FC-423 | — | — |
| FC-424 | — | — |
| FC-425 | — | — |
| FC-427 | — | — |
| FC-429 | — | — |
| FC-430 | — | — |
| FC-431 | — | — |
| FC-432 | — | — |
| FC-433 | — | — |
| FC-434 | — | — |
| FC-435 | — | — |
| FC-436 | — | — |
| FC-439 | — | — |
| FC-440 | — | OR-036, OR-037 |
| FC-441 | — | — |
| FC-442 | — | — |
| FC-443 | — | OR-038, OR-039 |
| FC-444 | — | — |
| FC-445 | — | — |
| FC-446 | — | OR-040, OR-041 |
| FC-447 | — | — |
| FC-448 | — | — |
| FC-449 | — | OR-042, OR-043 |
| FC-450 | — | — |
| FC-451 | — | — |
| FC-452 | — | OR-044, OR-045 |
| FC-453 | — | — |
| FC-454 | — | — |
| FC-455 | — | OR-046, OR-047 |
| FC-456 | — | — |
| FC-457 | — | — |
| FC-458 | — | OR-048, OR-049 |
| FC-459 | — | — |
| FC-460 | — | — |
| FC-461 | — | OR-050, OR-051 |
| FC-462 | — | — |
| FC-463 | — | — |
| FC-464 | — | OR-052, OR-053 |
| FC-465 | — | — |
| FC-466 | — | — |
| FC-467 | — | OR-054, OR-055 |
| FC-468 | — | — |
| FC-469 | — | — |
| FC-470 | — | OR-056, OR-057 |
| FC-471 | — | — |
| FC-472 | — | — |
| FC-473 | — | OR-058, OR-059 |
| FC-474 | — | — |
| FC-475 | — | — |
| FC-476 | — | OR-060, OR-061 |
| FC-477 | — | — |
| FC-478 | — | — |
| FC-479 | — | OR-062, OR-063 |
| FC-480 | — | — |
| FC-481 | — | — |
| FC-482 | — | OR-064, OR-065 |
| FC-483 | — | — |
| FC-484 | — | — |
| FC-485 | — | OR-066, OR-067 |
| FC-486 | — | — |
| FC-487 | — | — |

No status promotions or new dependency edges. All 187 remain incomplete.


## Batch 117 — Remaining prerequisite reconciliation

Reviewed all 187 incomplete consumers and 312 anchors; 97 consumers had no targeted review in Batches 101–116. See assurance/REMAINING-PREREQUISITE-RECONCILIATION.md for individual qualification gates. No status promotion or new edges.
