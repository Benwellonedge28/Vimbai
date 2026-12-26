# Batch 138 — Module visibility and public export qualification

Fresh complete `rust/crates/common/src/lib.rs` at commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `73ad8040a697df04af553b24bb660f5b624d1a4a`. Twelve public legacy modules: clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, money, normal, numbers. Three root reexported names: service_id, Money, MoneyError. Seven root public functions: py_round, py_round2, favorable_adverse, py_float_repr, with_id, secret_from_environment, secret_from. Preserve existing paths until consumer migration and compatibility qualification. Secret resolution belongs at Security/deployment boundary; do not add new public secret helpers. No fresh consumer import audit. No Rust compilation.

## Proposed visibility policy

Default private implementation modules; expose selected qualified functions and types through stable owning facades. Use pub(crate) only for justified cross-module collaboration and pub(super) for parent-scoped internals. Public signatures must not expose inaccessible types; private fields and validated constructors protect invariants, including deserialization. No glob reexports, accidental duplicate types, reverse dependencies on domains or Ledger Core, or feature-gated changes to mathematical semantics. Preserve legacy root exports until migration is proven. Test-only helpers must not enter release API. Each facade must explicitly enumerate admitted exports; all proposals remain pending semantic type binding. File-level dispositions below are not actual Rust visibility declarations.

## Individual file-level visibility review

| Contract | Path | Proposed disposition | Qualification requirement |
|---|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-002 | `src/numeric/decimal/parsing.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-003 | `src/numeric/decimal/comparison.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-005 | `src/numeric/decimal/canonical.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-006 | `src/numeric/integer/checked.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-007 | `src/numeric/integer/conversion.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-008 | `src/numeric/fractions/rational.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-009 | `src/numeric/fractions/ratio.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-010 | `src/numeric/fractions/percentage.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-011 | `src/numeric/precision/context.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-012 | `src/numeric/precision/exactness.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-013 | `src/numeric/precision/representability.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-014 | `src/numeric/precision/scale.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-015 | `src/numeric/rounding/modes.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-016 | `src/numeric/rounding/quantization.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-017 | `src/numeric/rounding/residual.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-019 | `src/numeric/approximation/finite.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-020 | `src/numeric/approximation/tolerance.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-021 | `src/numeric/approximation/interpolation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-022 | `src/numeric/approximation/solvers.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-023 | `src/numeric/approximation/transcendental.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-024 | `src/monetary/representation/amount.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-025 | `src/monetary/representation/currency_amount.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-026 | `src/monetary/representation/signed_amount.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-027 | `src/monetary/arithmetic/addition.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-031 | `src/monetary/arithmetic/division.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-032 | `src/monetary/conversion/exact.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-034 | `src/monetary/conversion/quantized.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-035 | `src/monetary/allocation/proportional.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-036 | `src/monetary/allocation/weighted.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-037 | `src/monetary/allocation/remainder.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-039 | `src/monetary/validation/amount.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-041 | `src/monetary/validation/scale.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-042 | `src/foundation/types.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-043 | `src/foundation/semantics.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-044 | `src/foundation/invariants.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-045 | `src/foundation/capabilities.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-046 | `src/errors/arithmetic.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-047 | `src/errors/compatibility.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-048 | `src/errors/conversion.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-049 | `src/errors/representation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-050 | `src/errors/resource.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-051 | `src/errors/temporal.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-052 | `src/errors/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-053 | `src/primitives/identifiers/representation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-054 | `src/primitives/identifiers/namespace.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-055 | `src/primitives/identifiers/parsing.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-056 | `src/primitives/identifiers/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-057 | `src/primitives/identifiers/generation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-058 | `src/primitives/versions/representation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-059 | `src/primitives/versions/comparison.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-060 | `src/primitives/versions/progression.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-061 | `src/primitives/sequences/representation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-062 | `src/primitives/sequences/progression.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-064 | `src/primitives/ranges/bounds.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-065 | `src/primitives/ranges/intervals.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-066 | `src/primitives/values/comparison.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-067 | `src/primitives/values/presence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-068 | `src/primitives/values/typed_value.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-069 | `src/accumulation/sum.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-070 | `src/accumulation/incremental.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-071 | `src/accumulation/keyed.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-072 | `src/accumulation/merge.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-073 | `src/accumulation/ordered.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-074 | `src/accumulation/signed_movement.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-075 | `src/temporal/civil_date.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-076 | `src/temporal/instant.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-077 | `src/temporal/duration.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-078 | `src/temporal/offset.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-079 | `src/temporal/interval.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-080 | `src/temporal/parsing.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-081 | `src/temporal/clocks/contract.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-082 | `src/temporal/clocks/supplied.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-083 | `src/temporal/clocks/system.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-084 | `src/cryptography/digest/algorithm.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-085 | `src/cryptography/digest/representation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-086 | `src/cryptography/digest/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-087 | `src/cryptography/hashing/sha256.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-088 | `src/cryptography/hashing/streaming.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-089 | `src/cryptography/hashing/verification.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-090 | `src/encoding/binary/base64.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-092 | `src/encoding/canonical/decimal.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-093 | `src/encoding/canonical/integer.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-094 | `src/encoding/canonical/ordering.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-095 | `src/encoding/canonical/text.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-096 | `src/encoding/structured/extraction.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-097 | `src/encoding/structured/presence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-098 | `src/encoding/structured/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-099 | `src/validation/numeric.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-100 | `src/validation/presence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-101 | `src/validation/range.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-102 | `src/validation/resource_budget.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-103 | `src/validation/text.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-104 | `src/compatibility/deprecated_exports.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-105 | `src/compatibility/legacy_decimal.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-107 | `src/compatibility/legacy_identifier.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-108 | `src/compatibility/legacy_payload.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-109 | `src/compatibility/legacy_rounding.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-111 | `src/accumulation/mod.rs` | Module assembly | Explicit child declarations: `src/accumulation/incremental.rs`, `src/accumulation/keyed.rs`, `src/accumulation/merge.rs`, `src/accumulation/ordered.rs`, `src/accumulation/signed_movement.rs`, `src/accumulation/sum.rs`; selective reexports only |
| FC-112 | `src/compatibility/mod.rs` | Module assembly | Explicit child declarations: `src/compatibility/deprecated_exports.rs`, `src/compatibility/legacy_decimal.rs`, `src/compatibility/legacy_decimal_text.rs`, `src/compatibility/legacy_identifier.rs`, `src/compatibility/legacy_payload.rs`, `src/compatibility/legacy_rounding.rs`, `src/compatibility/legacy_timestamp.rs`; selective reexports only |
| FC-113 | `src/cryptography/digest/mod.rs` | Module assembly | Explicit child declarations: `src/cryptography/digest/algorithm.rs`, `src/cryptography/digest/representation.rs`, `src/cryptography/digest/validation.rs`; selective reexports only |
| FC-114 | `src/cryptography/hashing/mod.rs` | Module assembly | Explicit child declarations: `src/cryptography/hashing/sha256.rs`, `src/cryptography/hashing/streaming.rs`, `src/cryptography/hashing/verification.rs`; selective reexports only |
| FC-115 | `src/cryptography/mod.rs` | Module assembly | Explicit child declarations: `src/cryptography/digest/mod.rs`, `src/cryptography/hashing/mod.rs`; selective reexports only |
| FC-116 | `src/encoding/binary/mod.rs` | Module assembly | Explicit child declarations: `src/encoding/binary/base64.rs`, `src/encoding/binary/hexadecimal.rs`; selective reexports only |
| FC-117 | `src/encoding/canonical/mod.rs` | Module assembly | Explicit child declarations: `src/encoding/canonical/decimal.rs`, `src/encoding/canonical/integer.rs`, `src/encoding/canonical/ordering.rs`, `src/encoding/canonical/text.rs`; selective reexports only |
| FC-118 | `src/encoding/mod.rs` | Module assembly | Explicit child declarations: `src/encoding/binary/mod.rs`, `src/encoding/canonical/mod.rs`, `src/encoding/structured/mod.rs`; selective reexports only |
| FC-119 | `src/encoding/structured/mod.rs` | Module assembly | Explicit child declarations: `src/encoding/structured/extraction.rs`, `src/encoding/structured/presence.rs`, `src/encoding/structured/validation.rs`; selective reexports only |
| FC-120 | `src/errors/mod.rs` | Module assembly | Explicit child declarations: `src/errors/arithmetic.rs`, `src/errors/compatibility.rs`, `src/errors/conversion.rs`, `src/errors/representation.rs`, `src/errors/resource.rs`, `src/errors/temporal.rs`, `src/errors/validation.rs`; selective reexports only |
| FC-121 | `src/foundation/mod.rs` | Module assembly | Explicit child declarations: `src/foundation/capabilities.rs`, `src/foundation/invariants.rs`, `src/foundation/semantics.rs`, `src/foundation/types.rs`; selective reexports only |
| FC-122 | `src/monetary/allocation/mod.rs` | Module assembly | Explicit child declarations: `src/monetary/allocation/proportional.rs`, `src/monetary/allocation/reconciliation.rs`, `src/monetary/allocation/remainder.rs`, `src/monetary/allocation/weighted.rs`; selective reexports only |
| FC-123 | `src/monetary/arithmetic/mod.rs` | Module assembly | Explicit child declarations: `src/monetary/arithmetic/addition.rs`, `src/monetary/arithmetic/comparison.rs`, `src/monetary/arithmetic/division.rs`, `src/monetary/arithmetic/multiplication.rs`, `src/monetary/arithmetic/subtraction.rs`; selective reexports only |
| FC-124 | `src/monetary/conversion/mod.rs` | Module assembly | Explicit child declarations: `src/monetary/conversion/exact.rs`, `src/monetary/conversion/loss_detection.rs`, `src/monetary/conversion/quantized.rs`; selective reexports only |
| FC-125 | `src/monetary/mod.rs` | Module assembly | Explicit child declarations: `src/monetary/allocation/mod.rs`, `src/monetary/arithmetic/mod.rs`, `src/monetary/conversion/mod.rs`, `src/monetary/representation/mod.rs`, `src/monetary/validation/mod.rs`; selective reexports only |
| FC-126 | `src/monetary/representation/mod.rs` | Module assembly | Explicit child declarations: `src/monetary/representation/amount.rs`, `src/monetary/representation/currency_amount.rs`, `src/monetary/representation/signed_amount.rs`; selective reexports only |
| FC-127 | `src/monetary/validation/mod.rs` | Module assembly | Explicit child declarations: `src/monetary/validation/amount.rs`, `src/monetary/validation/currency_compatibility.rs`, `src/monetary/validation/scale.rs`; selective reexports only |
| FC-128 | `src/numeric/approximation/mod.rs` | Module assembly | Explicit child declarations: `src/numeric/approximation/error_bounds.rs`, `src/numeric/approximation/finite.rs`, `src/numeric/approximation/interpolation.rs`, `src/numeric/approximation/solvers.rs`, `src/numeric/approximation/tolerance.rs`, `src/numeric/approximation/transcendental.rs`; selective reexports only |
| FC-129 | `src/numeric/decimal/mod.rs` | Module assembly | Explicit child declarations: `src/numeric/decimal/arithmetic.rs`, `src/numeric/decimal/canonical.rs`, `src/numeric/decimal/comparison.rs`, `src/numeric/decimal/parsing.rs`, `src/numeric/decimal/representation.rs`; selective reexports only |
| FC-130 | `src/numeric/fractions/mod.rs` | Module assembly | Explicit child declarations: `src/numeric/fractions/percentage.rs`, `src/numeric/fractions/ratio.rs`, `src/numeric/fractions/rational.rs`; selective reexports only |
| FC-131 | `src/numeric/integer/mod.rs` | Module assembly | Explicit child declarations: `src/numeric/integer/checked.rs`, `src/numeric/integer/conversion.rs`; selective reexports only |
| FC-132 | `src/numeric/mod.rs` | Module assembly | Explicit child declarations: `src/numeric/approximation/mod.rs`, `src/numeric/decimal/mod.rs`, `src/numeric/fractions/mod.rs`, `src/numeric/integer/mod.rs`, `src/numeric/precision/mod.rs`, `src/numeric/rounding/mod.rs`; selective reexports only |
| FC-133 | `src/numeric/precision/mod.rs` | Module assembly | Explicit child declarations: `src/numeric/precision/context.rs`, `src/numeric/precision/exactness.rs`, `src/numeric/precision/representability.rs`, `src/numeric/precision/scale.rs`; selective reexports only |
| FC-134 | `src/numeric/rounding/mod.rs` | Module assembly | Explicit child declarations: `src/numeric/rounding/modes.rs`, `src/numeric/rounding/quantization.rs`, `src/numeric/rounding/residual.rs`; selective reexports only |
| FC-135 | `src/primitives/identifiers/mod.rs` | Module assembly | Explicit child declarations: `src/primitives/identifiers/generation.rs`, `src/primitives/identifiers/namespace.rs`, `src/primitives/identifiers/parsing.rs`, `src/primitives/identifiers/representation.rs`, `src/primitives/identifiers/validation.rs`; selective reexports only |
| FC-136 | `src/primitives/mod.rs` | Module assembly | Explicit child declarations: `src/primitives/identifiers/mod.rs`, `src/primitives/ranges/mod.rs`, `src/primitives/sequences/mod.rs`, `src/primitives/values/mod.rs`, `src/primitives/versions/mod.rs`; selective reexports only |
| FC-137 | `src/primitives/ranges/mod.rs` | Module assembly | Explicit child declarations: `src/primitives/ranges/bounds.rs`, `src/primitives/ranges/intervals.rs`; selective reexports only |
| FC-138 | `src/primitives/sequences/mod.rs` | Module assembly | Explicit child declarations: `src/primitives/sequences/exhaustion.rs`, `src/primitives/sequences/progression.rs`, `src/primitives/sequences/representation.rs`; selective reexports only |
| FC-139 | `src/primitives/values/mod.rs` | Module assembly | Explicit child declarations: `src/primitives/values/comparison.rs`, `src/primitives/values/presence.rs`, `src/primitives/values/typed_value.rs`; selective reexports only |
| FC-140 | `src/primitives/versions/mod.rs` | Module assembly | Explicit child declarations: `src/primitives/versions/comparison.rs`, `src/primitives/versions/progression.rs`, `src/primitives/versions/representation.rs`; selective reexports only |
| FC-141 | `src/temporal/clocks/mod.rs` | Module assembly | Explicit child declarations: `src/temporal/clocks/contract.rs`, `src/temporal/clocks/supplied.rs`, `src/temporal/clocks/system.rs`; selective reexports only |
| FC-142 | `src/temporal/mod.rs` | Module assembly | Explicit child declarations: `src/temporal/civil_date.rs`, `src/temporal/clocks/mod.rs`, `src/temporal/duration.rs`, `src/temporal/instant.rs`, `src/temporal/interval.rs`, `src/temporal/offset.rs`, `src/temporal/parsing.rs`; selective reexports only |
| FC-143 | `src/validation/mod.rs` | Module assembly | Explicit child declarations: `src/validation/numeric.rs`, `src/validation/presence.rs`, `src/validation/range.rs`, `src/validation/resource_budget.rs`, `src/validation/text.rs`; selective reexports only |
| FC-144 | `src/clock.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-145 | `src/currencies.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-146 | `src/iso_currencies.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-147 | `src/dates.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-148 | `src/document_money.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-149 | `src/fx.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-150 | `src/hash.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-151 | `src/ids.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-152 | `src/ledger.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-153 | `src/money.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-154 | `src/normal.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-155 | `src/numbers.rs` | Implementation | Preserve observed legacy visibility where applicable; no new root export without review |
| FC-156 | `src/lib.rs` | Root facade | Preserve observed legacy modules and root names; admit new facades only after compile and consumer checks |
| FC-157 | `src/currency/compatibility/legacy.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-158 | `src/currency/compatibility/mod.rs` | Module assembly | Explicit child declarations: `src/currency/compatibility/legacy.rs`; selective reexports only |
| FC-159 | `src/currency/conversion/mod.rs` | Module assembly | Explicit child declarations: `src/currency/conversion/rates.rs`, `src/currency/conversion/redenomination.rs`, `src/currency/conversion/rounding.rs`; selective reexports only |
| FC-160 | `src/currency/conversion/rates.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-161 | `src/currency/conversion/redenomination.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-162 | `src/currency/conversion/rounding.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-163 | `src/currency/denomination/mod.rs` | Module assembly | Explicit child declarations: `src/currency/denomination/subdivision.rs`; selective reexports only |
| FC-164 | `src/currency/denomination/subdivision.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-165 | `src/currency/identity/mod.rs` | Module assembly | Explicit child declarations: `src/currency/identity/registry.rs`; selective reexports only |
| FC-166 | `src/currency/identity/registry.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-167 | `src/currency/mod.rs` | Module assembly | Explicit child declarations: `src/currency/compatibility/mod.rs`, `src/currency/conversion/mod.rs`, `src/currency/denomination/mod.rs`, `src/currency/identity/mod.rs`; selective reexports only |
| FC-168 | `src/units/conversion/affine.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-169 | `src/units/conversion/contextual.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-170 | `src/units/conversion/linear.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-171 | `src/units/conversion/mod.rs` | Module assembly | Explicit child declarations: `src/units/conversion/affine.rs`, `src/units/conversion/contextual.rs`, `src/units/conversion/linear.rs`; selective reexports only |
| FC-172 | `src/units/dimensions/algebra.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-173 | `src/units/dimensions/mod.rs` | Module assembly | Explicit child declarations: `src/units/dimensions/algebra.rs`; selective reexports only |
| FC-174 | `src/units/identity/mod.rs` | Module assembly | Explicit child declarations: `src/units/identity/registry.rs`; selective reexports only |
| FC-175 | `src/units/identity/registry.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-176 | `src/units/mod.rs` | Module assembly | Explicit child declarations: `src/units/conversion/mod.rs`, `src/units/dimensions/mod.rs`, `src/units/identity/mod.rs`, `src/units/quantities/mod.rs`; selective reexports only |
| FC-177 | `src/units/quantities/allocation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-178 | `src/units/quantities/mod.rs` | Module assembly | Explicit child declarations: `src/units/quantities/allocation.rs`; selective reexports only |
| FC-179 | `src/calendar/business/adjustment.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-180 | `src/calendar/business/editions.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-181 | `src/calendar/business/mod.rs` | Module assembly | Explicit child declarations: `src/calendar/business/adjustment.rs`, `src/calendar/business/editions.rs`; selective reexports only |
| FC-182 | `src/calendar/civil/mod.rs` | Module assembly | Explicit child declarations: `src/calendar/civil/validation.rs`; selective reexports only |
| FC-183 | `src/calendar/civil/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-184 | `src/calendar/compatibility/legacy.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-185 | `src/calendar/compatibility/mod.rs` | Module assembly | Explicit child declarations: `src/calendar/compatibility/legacy.rs`; selective reexports only |
| FC-186 | `src/calendar/day_count/conventions.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-187 | `src/calendar/day_count/mod.rs` | Module assembly | Explicit child declarations: `src/calendar/day_count/conventions.rs`; selective reexports only |
| FC-188 | `src/calendar/intervals/boundaries.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-189 | `src/calendar/intervals/mod.rs` | Module assembly | Explicit child declarations: `src/calendar/intervals/boundaries.rs`; selective reexports only |
| FC-190 | `src/calendar/mod.rs` | Module assembly | Explicit child declarations: `src/calendar/business/mod.rs`, `src/calendar/civil/mod.rs`, `src/calendar/compatibility/mod.rs`, `src/calendar/day_count/mod.rs`, `src/calendar/intervals/mod.rs`, `src/calendar/temporal/mod.rs`; selective reexports only |
| FC-191 | `src/calendar/temporal/mod.rs` | Module assembly | Explicit child declarations: `src/calendar/temporal/zones.rs`; selective reexports only |
| FC-192 | `src/calendar/temporal/zones.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-193 | `src/jurisdiction/applicability/context.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-194 | `src/jurisdiction/applicability/mod.rs` | Module assembly | Explicit child declarations: `src/jurisdiction/applicability/context.rs`; selective reexports only |
| FC-195 | `src/jurisdiction/authority/instruments.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-196 | `src/jurisdiction/authority/mod.rs` | Module assembly | Explicit child declarations: `src/jurisdiction/authority/instruments.rs`; selective reexports only |
| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-198 | `src/jurisdiction/compatibility/mod.rs` | Module assembly | Explicit child declarations: `src/jurisdiction/compatibility/mapping.rs`; selective reexports only |
| FC-199 | `src/jurisdiction/identity/authority.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-200 | `src/jurisdiction/identity/mod.rs` | Module assembly | Explicit child declarations: `src/jurisdiction/identity/authority.rs`; selective reexports only |
| FC-201 | `src/jurisdiction/mod.rs` | Module assembly | Explicit child declarations: `src/jurisdiction/applicability/mod.rs`, `src/jurisdiction/authority/mod.rs`, `src/jurisdiction/compatibility/mod.rs`, `src/jurisdiction/identity/mod.rs`, `src/jurisdiction/registry/mod.rs`, `src/jurisdiction/territory/mod.rs`, `src/jurisdiction/validity/mod.rs`; selective reexports only |
| FC-202 | `src/jurisdiction/registry/mod.rs` | Module assembly | Explicit child declarations: `src/jurisdiction/registry/validation.rs`; selective reexports only |
| FC-203 | `src/jurisdiction/registry/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-204 | `src/jurisdiction/territory/mod.rs` | Module assembly | Explicit child declarations: `src/jurisdiction/territory/relationships.rs`; selective reexports only |
| FC-205 | `src/jurisdiction/territory/relationships.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-207 | `src/jurisdiction/validity/mod.rs` | Module assembly | Explicit child declarations: `src/jurisdiction/validity/bitemporal.rs`; selective reexports only |
| FC-208 | `src/classification/codes/mod.rs` | Module assembly | Explicit child declarations: `src/classification/codes/validation.rs`; selective reexports only |
| FC-209 | `src/classification/codes/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-211 | `src/classification/concepts/mod.rs` | Module assembly | Explicit child declarations: `src/classification/concepts/hierarchy.rs`; selective reexports only |
| FC-212 | `src/classification/extensions/mod.rs` | Module assembly | Explicit child declarations: `src/classification/extensions/namespaces.rs`; selective reexports only |
| FC-213 | `src/classification/extensions/namespaces.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-214 | `src/classification/history/mod.rs` | Module assembly | Explicit child declarations: `src/classification/history/retirement.rs`; selective reexports only |
| FC-215 | `src/classification/history/retirement.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-216 | `src/classification/labels/localisation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-217 | `src/classification/labels/mod.rs` | Module assembly | Explicit child declarations: `src/classification/labels/localisation.rs`; selective reexports only |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-219 | `src/classification/mappings/mod.rs` | Module assembly | Explicit child declarations: `src/classification/mappings/crosswalk.rs`; selective reexports only |
| FC-220 | `src/classification/mod.rs` | Module assembly | Explicit child declarations: `src/classification/codes/mod.rs`, `src/classification/concepts/mod.rs`, `src/classification/extensions/mod.rs`, `src/classification/history/mod.rs`, `src/classification/labels/mod.rs`, `src/classification/mappings/mod.rs`, `src/classification/schemes/mod.rs`; selective reexports only |
| FC-221 | `src/classification/schemes/identity.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-222 | `src/classification/schemes/mod.rs` | Module assembly | Explicit child declarations: `src/classification/schemes/identity.rs`; selective reexports only |
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-224 | `src/standards/adoption/mod.rs` | Module assembly | Explicit child declarations: `src/standards/adoption/jurisdiction.rs`; selective reexports only |
| FC-225 | `src/standards/editions/mod.rs` | Module assembly | Explicit child declarations: `src/standards/editions/validity.rs`; selective reexports only |
| FC-226 | `src/standards/editions/validity.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-227 | `src/standards/identity/issuers.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-228 | `src/standards/identity/mod.rs` | Module assembly | Explicit child declarations: `src/standards/identity/issuers.rs`; selective reexports only |
| FC-229 | `src/standards/mod.rs` | Module assembly | Explicit child declarations: `src/standards/adoption/mod.rs`, `src/standards/editions/mod.rs`, `src/standards/identity/mod.rs`, `src/standards/policy/mod.rs`, `src/standards/provisions/mod.rs`, `src/standards/registry/mod.rs`, `src/standards/relationships/mod.rs`; selective reexports only |
| FC-230 | `src/standards/policy/evidence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-231 | `src/standards/policy/mod.rs` | Module assembly | Explicit child declarations: `src/standards/policy/evidence.rs`; selective reexports only |
| FC-232 | `src/standards/provisions/mod.rs` | Module assembly | Explicit child declarations: `src/standards/provisions/references.rs`; selective reexports only |
| FC-233 | `src/standards/provisions/references.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-234 | `src/standards/registry/mod.rs` | Module assembly | Explicit child declarations: `src/standards/registry/validation.rs`; selective reexports only |
| FC-235 | `src/standards/registry/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-236 | `src/standards/relationships/mod.rs` | Module assembly | Explicit child declarations: `src/standards/relationships/supersession.rs`; selective reexports only |
| FC-237 | `src/standards/relationships/supersession.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-238 | `src/internationalisation/compatibility/mod.rs` | Module assembly | Explicit child declarations: `src/internationalisation/compatibility/versions.rs`; selective reexports only |
| FC-239 | `src/internationalisation/compatibility/versions.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-240 | `src/internationalisation/currency/mod.rs` | Module assembly | Explicit child declarations: `src/internationalisation/currency/presentation.rs`; selective reexports only |
| FC-241 | `src/internationalisation/currency/presentation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-242 | `src/internationalisation/dates/mod.rs` | Module assembly | Explicit child declarations: `src/internationalisation/dates/presentation.rs`; selective reexports only |
| FC-243 | `src/internationalisation/dates/presentation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-244 | `src/internationalisation/locale/identity.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-245 | `src/internationalisation/locale/mod.rs` | Module assembly | Explicit child declarations: `src/internationalisation/locale/identity.rs`; selective reexports only |
| FC-246 | `src/internationalisation/mod.rs` | Module assembly | Explicit child declarations: `src/internationalisation/compatibility/mod.rs`, `src/internationalisation/currency/mod.rs`, `src/internationalisation/dates/mod.rs`, `src/internationalisation/locale/mod.rs`, `src/internationalisation/numbers/mod.rs`, `src/internationalisation/text/mod.rs`; selective reexports only |
| FC-247 | `src/internationalisation/numbers/formatting.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-248 | `src/internationalisation/numbers/mod.rs` | Module assembly | Explicit child declarations: `src/internationalisation/numbers/formatting.rs`, `src/internationalisation/numbers/parsing.rs`; selective reexports only |
| FC-249 | `src/internationalisation/numbers/parsing.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-250 | `src/internationalisation/text/direction.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-251 | `src/internationalisation/text/messages.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-252 | `src/internationalisation/text/mod.rs` | Module assembly | Explicit child declarations: `src/internationalisation/text/direction.rs`, `src/internationalisation/text/messages.rs`; selective reexports only |
| FC-253 | `src/commodities/delivery/mod.rs` | Module assembly | Explicit child declarations: `src/commodities/delivery/reference.rs`; selective reexports only |
| FC-254 | `src/commodities/delivery/reference.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-255 | `src/commodities/grades/mod.rs` | Module assembly | Explicit child declarations: `src/commodities/grades/specifications.rs`; selective reexports only |
| FC-256 | `src/commodities/grades/specifications.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-257 | `src/commodities/history/mapping.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-258 | `src/commodities/history/mod.rs` | Module assembly | Explicit child declarations: `src/commodities/history/mapping.rs`; selective reexports only |
| FC-259 | `src/commodities/identity/mod.rs` | Module assembly | Explicit child declarations: `src/commodities/identity/registry.rs`; selective reexports only |
| FC-260 | `src/commodities/identity/registry.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-261 | `src/commodities/mod.rs` | Module assembly | Explicit child declarations: `src/commodities/delivery/mod.rs`, `src/commodities/grades/mod.rs`, `src/commodities/history/mod.rs`, `src/commodities/identity/mod.rs`, `src/commodities/pricing/mod.rs`, `src/commodities/quality/mod.rs`, `src/commodities/quantity/mod.rs`; selective reexports only |
| FC-262 | `src/commodities/pricing/mod.rs` | Module assembly | Explicit child declarations: `src/commodities/pricing/reference.rs`; selective reexports only |
| FC-263 | `src/commodities/pricing/reference.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-264 | `src/commodities/quality/evidence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-265 | `src/commodities/quality/mod.rs` | Module assembly | Explicit child declarations: `src/commodities/quality/evidence.rs`; selective reexports only |
| FC-266 | `src/commodities/quantity/basis.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-267 | `src/commodities/quantity/mod.rs` | Module assembly | Explicit child declarations: `src/commodities/quantity/basis.rs`; selective reexports only |
| FC-268 | `src/contracts/amendments/lineage.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-269 | `src/contracts/amendments/mod.rs` | Module assembly | Explicit child declarations: `src/contracts/amendments/lineage.rs`; selective reexports only |
| FC-270 | `src/contracts/evidence/mod.rs` | Module assembly | Explicit child declarations: `src/contracts/evidence/validation.rs`; selective reexports only |
| FC-271 | `src/contracts/evidence/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-272 | `src/contracts/identity/mod.rs` | Module assembly | Explicit child declarations: `src/contracts/identity/revisions.rs`; selective reexports only |
| FC-273 | `src/contracts/identity/revisions.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-274 | `src/contracts/mod.rs` | Module assembly | Explicit child declarations: `src/contracts/amendments/mod.rs`, `src/contracts/evidence/mod.rs`, `src/contracts/identity/mod.rs`, `src/contracts/terms/mod.rs`; selective reexports only |
| FC-275 | `src/contracts/terms/consideration.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-276 | `src/contracts/terms/contingencies.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-277 | `src/contracts/terms/mod.rs` | Module assembly | Explicit child declarations: `src/contracts/terms/consideration.rs`, `src/contracts/terms/contingencies.rs`, `src/contracts/terms/rights.rs`, `src/contracts/terms/schedules.rs`; selective reexports only |
| FC-278 | `src/contracts/terms/rights.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-279 | `src/contracts/terms/schedules.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-280 | `src/financial_instruments/classification/evidence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-281 | `src/financial_instruments/classification/mod.rs` | Module assembly | Explicit child declarations: `src/financial_instruments/classification/evidence.rs`; selective reexports only |
| FC-282 | `src/financial_instruments/history/mod.rs` | Module assembly | Explicit child declarations: `src/financial_instruments/history/revisions.rs`; selective reexports only |
| FC-283 | `src/financial_instruments/history/revisions.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-284 | `src/financial_instruments/identity/mod.rs` | Module assembly | Explicit child declarations: `src/financial_instruments/identity/registry.rs`; selective reexports only |
| FC-285 | `src/financial_instruments/identity/registry.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-286 | `src/financial_instruments/mod.rs` | Module assembly | Explicit child declarations: `src/financial_instruments/classification/mod.rs`, `src/financial_instruments/history/mod.rs`, `src/financial_instruments/identity/mod.rs`, `src/financial_instruments/terms/mod.rs`; selective reexports only |
| FC-287 | `src/financial_instruments/terms/cash_flows.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-288 | `src/financial_instruments/terms/collective.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-289 | `src/financial_instruments/terms/contingent.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-290 | `src/financial_instruments/terms/debt.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-291 | `src/financial_instruments/terms/derivatives.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-292 | `src/financial_instruments/terms/equity.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-293 | `src/financial_instruments/terms/mod.rs` | Module assembly | Explicit child declarations: `src/financial_instruments/terms/cash_flows.rs`, `src/financial_instruments/terms/collective.rs`, `src/financial_instruments/terms/contingent.rs`, `src/financial_instruments/terms/debt.rs`, `src/financial_instruments/terms/derivatives.rs`, `src/financial_instruments/terms/equity.rs`; selective reexports only |
| FC-294 | `src/economic_events/effects/mod.rs` | Module assembly | Explicit child declarations: `src/economic_events/effects/references.rs`; selective reexports only |
| FC-295 | `src/economic_events/effects/references.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-296 | `src/economic_events/evidence/mod.rs` | Module assembly | Explicit child declarations: `src/economic_events/evidence/provenance.rs`; selective reexports only |
| FC-297 | `src/economic_events/evidence/provenance.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-298 | `src/economic_events/facts/mod.rs` | Module assembly | Explicit child declarations: `src/economic_events/facts/resources.rs`; selective reexports only |
| FC-299 | `src/economic_events/facts/resources.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-300 | `src/economic_events/identity/mod.rs` | Module assembly | Explicit child declarations: `src/economic_events/identity/occurrence.rs`; selective reexports only |
| FC-301 | `src/economic_events/identity/occurrence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-302 | `src/economic_events/mod.rs` | Module assembly | Explicit child declarations: `src/economic_events/effects/mod.rs`, `src/economic_events/evidence/mod.rs`, `src/economic_events/facts/mod.rs`, `src/economic_events/identity/mod.rs`, `src/economic_events/relationships/mod.rs`, `src/economic_events/taxonomy/mod.rs`, `src/economic_events/temporal/mod.rs`; selective reexports only |
| FC-303 | `src/economic_events/relationships/causality.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-304 | `src/economic_events/relationships/mod.rs` | Module assembly | Explicit child declarations: `src/economic_events/relationships/causality.rs`; selective reexports only |
| FC-305 | `src/economic_events/taxonomy/kinds.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-306 | `src/economic_events/taxonomy/mod.rs` | Module assembly | Explicit child declarations: `src/economic_events/taxonomy/kinds.rs`; selective reexports only |
| FC-307 | `src/economic_events/temporal/mod.rs` | Module assembly | Explicit child declarations: `src/economic_events/temporal/occurrence.rs`; selective reexports only |
| FC-308 | `src/economic_events/temporal/occurrence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-309 | `src/financial_math/cash_flows/mod.rs` | Module assembly | Explicit child declarations: `src/financial_math/cash_flows/present_value.rs`; selective reexports only |
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-311 | `src/financial_math/curves/interpolation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-312 | `src/financial_math/curves/mod.rs` | Module assembly | Explicit child declarations: `src/financial_math/curves/interpolation.rs`; selective reexports only |
| FC-313 | `src/financial_math/mod.rs` | Module assembly | Explicit child declarations: `src/financial_math/cash_flows/mod.rs`, `src/financial_math/curves/mod.rs`, `src/financial_math/rates/mod.rs`, `src/financial_math/results/mod.rs`, `src/financial_math/schedules/mod.rs`, `src/financial_math/sensitivity/mod.rs`, `src/financial_math/solvers/mod.rs`, `src/financial_math/time_value/mod.rs`; selective reexports only |
| FC-314 | `src/financial_math/rates/conventions.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-315 | `src/financial_math/rates/mod.rs` | Module assembly | Explicit child declarations: `src/financial_math/rates/conventions.rs`; selective reexports only |
| FC-316 | `src/financial_math/results/mod.rs` | Module assembly | Explicit child declarations: `src/financial_math/results/quantisation.rs`; selective reexports only |
| FC-317 | `src/financial_math/results/quantisation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-319 | `src/financial_math/schedules/mod.rs` | Module assembly | Explicit child declarations: `src/financial_math/schedules/amortisation.rs`; selective reexports only |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | Module assembly | Explicit child declarations: `src/financial_math/sensitivity/derivatives.rs`; selective reexports only |
| FC-322 | `src/financial_math/solvers/irr.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-323 | `src/financial_math/solvers/mod.rs` | Module assembly | Explicit child declarations: `src/financial_math/solvers/irr.rs`; selective reexports only |
| FC-324 | `src/financial_math/time_value/discounting.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-325 | `src/financial_math/time_value/mod.rs` | Module assembly | Explicit child declarations: `src/financial_math/time_value/discounting.rs`; selective reexports only |
| FC-326 | `src/statistics/aggregation/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/aggregation/scenarios.rs`; selective reexports only |
| FC-327 | `src/statistics/aggregation/scenarios.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-328 | `src/statistics/descriptive/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/descriptive/moments.rs`; selective reexports only |
| FC-329 | `src/statistics/descriptive/moments.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-330 | `src/statistics/distributions/continuous.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-331 | `src/statistics/distributions/discrete.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-332 | `src/statistics/distributions/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/distributions/continuous.rs`, `src/statistics/distributions/discrete.rs`; selective reexports only |
| FC-333 | `src/statistics/estimation/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/estimation/regression.rs`; selective reexports only |
| FC-334 | `src/statistics/estimation/regression.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-335 | `src/statistics/forecasting/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/forecasting/time_series.rs`; selective reexports only |
| FC-336 | `src/statistics/forecasting/time_series.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-337 | `src/statistics/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/aggregation/mod.rs`, `src/statistics/descriptive/mod.rs`, `src/statistics/distributions/mod.rs`, `src/statistics/estimation/mod.rs`, `src/statistics/forecasting/mod.rs`, `src/statistics/probability/mod.rs`, `src/statistics/ranking/mod.rs`, `src/statistics/sampling/mod.rs`, `src/statistics/uncertainty/mod.rs`; selective reexports only |
| FC-338 | `src/statistics/probability/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/probability/weights.rs`; selective reexports only |
| FC-339 | `src/statistics/probability/weights.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-340 | `src/statistics/ranking/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/ranking/quantiles.rs`; selective reexports only |
| FC-341 | `src/statistics/ranking/quantiles.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-342 | `src/statistics/sampling/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/sampling/reproducibility.rs`; selective reexports only |
| FC-343 | `src/statistics/sampling/reproducibility.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-344 | `src/statistics/uncertainty/intervals.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-345 | `src/statistics/uncertainty/mod.rs` | Module assembly | Explicit child declarations: `src/statistics/uncertainty/intervals.rs`; selective reexports only |
| FC-346 | `src/actuarial/annuities/life_contingent.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-347 | `src/actuarial/annuities/mod.rs` | Module assembly | Explicit child declarations: `src/actuarial/annuities/life_contingent.rs`; selective reexports only |
| FC-348 | `src/actuarial/assumptions/editions.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-349 | `src/actuarial/assumptions/mod.rs` | Module assembly | Explicit child declarations: `src/actuarial/assumptions/editions.rs`; selective reexports only |
| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-351 | `src/actuarial/cash_flows/mod.rs` | Module assembly | Explicit child declarations: `src/actuarial/cash_flows/contingencies.rs`; selective reexports only |
| FC-352 | `src/actuarial/experience/assumption_changes.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-353 | `src/actuarial/experience/mod.rs` | Module assembly | Explicit child declarations: `src/actuarial/experience/assumption_changes.rs`; selective reexports only |
| FC-354 | `src/actuarial/life_tables/mod.rs` | Module assembly | Explicit child declarations: `src/actuarial/life_tables/validation.rs`; selective reexports only |
| FC-355 | `src/actuarial/life_tables/validation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-356 | `src/actuarial/mod.rs` | Module assembly | Explicit child declarations: `src/actuarial/annuities/mod.rs`, `src/actuarial/assumptions/mod.rs`, `src/actuarial/cash_flows/mod.rs`, `src/actuarial/experience/mod.rs`, `src/actuarial/life_tables/mod.rs`, `src/actuarial/models/mod.rs`, `src/actuarial/results/mod.rs`, `src/actuarial/survival/mod.rs`; selective reexports only |
| FC-357 | `src/actuarial/models/mod.rs` | Module assembly | Explicit child declarations: `src/actuarial/models/projection.rs`; selective reexports only |
| FC-358 | `src/actuarial/models/projection.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-359 | `src/actuarial/results/assurance.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-360 | `src/actuarial/results/mod.rs` | Module assembly | Explicit child declarations: `src/actuarial/results/assurance.rs`; selective reexports only |
| FC-361 | `src/actuarial/survival/mod.rs` | Module assembly | Explicit child declarations: `src/actuarial/survival/transitions.rs`; selective reexports only |
| FC-362 | `src/actuarial/survival/transitions.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-363 | `src/market_data/curves/mod.rs` | Module assembly | Explicit child declarations: `src/market_data/curves/observations.rs`; selective reexports only |
| FC-364 | `src/market_data/curves/observations.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-365 | `src/market_data/datasets/mod.rs` | Module assembly | Explicit child declarations: `src/market_data/datasets/portability.rs`; selective reexports only |
| FC-366 | `src/market_data/datasets/portability.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-367 | `src/market_data/exchange_rates/authority.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-368 | `src/market_data/exchange_rates/mod.rs` | Module assembly | Explicit child declarations: `src/market_data/exchange_rates/authority.rs`; selective reexports only |
| FC-369 | `src/market_data/mod.rs` | Module assembly | Explicit child declarations: `src/market_data/curves/mod.rs`, `src/market_data/datasets/mod.rs`, `src/market_data/exchange_rates/mod.rs`, `src/market_data/observations/mod.rs`, `src/market_data/quality/mod.rs`, `src/market_data/quotes/mod.rs`, `src/market_data/selection/mod.rs`, `src/market_data/series/mod.rs`; selective reexports only |
| FC-370 | `src/market_data/observations/identity.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-371 | `src/market_data/observations/mod.rs` | Module assembly | Explicit child declarations: `src/market_data/observations/identity.rs`, `src/market_data/observations/time.rs`; selective reexports only |
| FC-372 | `src/market_data/observations/time.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-373 | `src/market_data/quality/eligibility.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-374 | `src/market_data/quality/mod.rs` | Module assembly | Explicit child declarations: `src/market_data/quality/eligibility.rs`; selective reexports only |
| FC-375 | `src/market_data/quotes/mod.rs` | Module assembly | Explicit child declarations: `src/market_data/quotes/normalisation.rs`; selective reexports only |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-377 | `src/market_data/selection/evidence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-378 | `src/market_data/selection/mod.rs` | Module assembly | Explicit child declarations: `src/market_data/selection/evidence.rs`; selective reexports only |
| FC-379 | `src/market_data/series/mod.rs` | Module assembly | Explicit child declarations: `src/market_data/series/revisions.rs`; selective reexports only |
| FC-380 | `src/market_data/series/revisions.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-381 | `src/valuation/approaches/cost.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-382 | `src/valuation/approaches/income.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-383 | `src/valuation/approaches/market.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-384 | `src/valuation/approaches/mod.rs` | Module assembly | Explicit child declarations: `src/valuation/approaches/cost.rs`, `src/valuation/approaches/income.rs`, `src/valuation/approaches/market.rs`; selective reexports only |
| FC-385 | `src/valuation/history/mod.rs` | Module assembly | Explicit child declarations: `src/valuation/history/reproduction.rs`; selective reexports only |
| FC-386 | `src/valuation/history/reproduction.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-387 | `src/valuation/inputs/evidence.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-388 | `src/valuation/inputs/mod.rs` | Module assembly | Explicit child declarations: `src/valuation/inputs/evidence.rs`; selective reexports only |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-390 | `src/valuation/measurement/mod.rs` | Module assembly | Explicit child declarations: `src/valuation/measurement/hierarchy.rs`, `src/valuation/measurement/recoverable.rs`; selective reexports only |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-392 | `src/valuation/methods/mod.rs` | Module assembly | Explicit child declarations: `src/valuation/methods/registry.rs`; selective reexports only |
| FC-393 | `src/valuation/methods/registry.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-394 | `src/valuation/mod.rs` | Module assembly | Explicit child declarations: `src/valuation/approaches/mod.rs`, `src/valuation/history/mod.rs`, `src/valuation/inputs/mod.rs`, `src/valuation/measurement/mod.rs`, `src/valuation/methods/mod.rs`, `src/valuation/pricing/mod.rs`, `src/valuation/results/mod.rs`, `src/valuation/uncertainty/mod.rs`; selective reexports only |
| FC-395 | `src/valuation/pricing/mod.rs` | Module assembly | Explicit child declarations: `src/valuation/pricing/options.rs`; selective reexports only |
| FC-396 | `src/valuation/pricing/options.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-397 | `src/valuation/results/mod.rs` | Module assembly | Explicit child declarations: `src/valuation/results/quantisation.rs`; selective reexports only |
| FC-398 | `src/valuation/results/quantisation.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-399 | `src/valuation/uncertainty/mod.rs` | Module assembly | Explicit child declarations: `src/valuation/uncertainty/sensitivity.rs`; selective reexports only |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Implementation | Private module by default; qualify named function/type reexports and validate reachable signature types |
| FC-401 | `COMMON-DESIGN.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-402 | `Cargo.toml` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-403 | `benches/accumulation.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-404 | `benches/allocation.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-405 | `benches/encoding.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-406 | `benches/hashing.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-407 | `benches/identifiers.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-408 | `benches/monetary.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-409 | `benches/numerical.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-410 | `conformance/PORTABLE-CONFORMANCE.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-411 | `examples/exact_money.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-412 | `specifications/CANONICAL-ENCODING.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-413 | `specifications/EXACT-NUMERIC-SEMANTICS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-414 | `specifications/MONETARY-SEMANTICS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-415 | `specifications/RESOURCE-AND-FAILURE-MODEL.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-416 | `test_vectors/arithmetic/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-417 | `test_vectors/compatibility/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-418 | `test_vectors/cryptographic/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-419 | `test_vectors/manifest.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-420 | `test_vectors/monetary/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-421 | `test_vectors/temporal/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-422 | `tests/allocation/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-423 | `tests/arithmetic/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-424 | `tests/compatibility/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-425 | `tests/concurrency/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-426 | `tests/conformance.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-427 | `tests/conformance/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-428 | `tests/cross_component.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-429 | `tests/cryptography/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-430 | `tests/determinism/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-431 | `tests/encoding/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-432 | `tests/identifiers/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-433 | `tests/monetary/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-434 | `tests/precision/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-435 | `tests/properties/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-436 | `tests/resource_limits/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-437 | `tests/secret.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-438 | `tests/specialists.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-439 | `tests/temporal/cases.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-440 | `specifications/currency/IDENTITY-AND-DENOMINATION.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-441 | `test_vectors/currency/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-442 | `tests/currency/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-443 | `specifications/financial_instruments/PAYOFF-SEMANTICS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-444 | `test_vectors/financial_instruments/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-445 | `tests/financial_instruments/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-446 | `specifications/units/DIMENSIONAL-ALGEBRA.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-447 | `test_vectors/units/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-448 | `tests/units/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-449 | `specifications/commodities/REFERENCE-SEMANTICS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-450 | `test_vectors/commodities/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-451 | `tests/commodities/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-452 | `specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-453 | `test_vectors/jurisdiction/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-454 | `tests/jurisdiction/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-455 | `specifications/calendar/TEMPORAL-CONVENTIONS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-456 | `test_vectors/calendar/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-457 | `tests/calendar/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-458 | `specifications/classification/SCHEME-SEMANTICS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-459 | `test_vectors/classification/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-460 | `tests/classification/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-461 | `specifications/standards/EDITION-AND-ADOPTION.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-462 | `test_vectors/standards/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-463 | `tests/standards/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-464 | `specifications/market_data/OBSERVATION-PROVENANCE.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-465 | `test_vectors/market_data/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-466 | `tests/market_data/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-467 | `specifications/valuation/MEASUREMENT-MODELS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-468 | `test_vectors/valuation/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-469 | `tests/valuation/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-470 | `specifications/financial_math/FINANCIAL-MODELS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-471 | `test_vectors/financial_math/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-472 | `tests/financial_math/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-473 | `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-474 | `test_vectors/actuarial/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-475 | `tests/actuarial/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-476 | `specifications/economic_events/OCCURRENCE-SEMANTICS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-477 | `test_vectors/economic_events/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-478 | `tests/economic_events/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-479 | `specifications/contracts/TERM-SEMANTICS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-480 | `test_vectors/contracts/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-481 | `tests/contracts/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-482 | `specifications/statistics/STATISTICAL-MODELS.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-483 | `test_vectors/statistics/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-484 | `tests/statistics/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-485 | `specifications/internationalisation/PRESENTATION.md` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-486 | `test_vectors/internationalisation/vectors.json` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |
| FC-487 | `tests/internationalisation/contracts.rs` | Supporting artifact | No production module export; qualify artifact-specific build or test entry point |

## Structural checks

{'Implementation': 246, 'Module assembly': 153, 'Root facade': 1, 'Supporting artifact': 87}

Nested implementation paths lacking registered immediate mod.rs: none. This is a path check, not proof of Rust module resolution.

## Numerical extensions

All fourteen proposed paths remain unadmitted. The three mod.rs files assemble their own direct children only; eleven implementation files default private with selected exports through the numerical facade after binding. Optimisation search-driver ownership remains open.

## Admission tests (proposed, not executed)

Compile external consumer importing each admitted facade and legacy export; compile-fail direct private-module access and invalid struct construction; check public signature reachability and feature combinations; verify no test-only symbol in release API; compare API snapshots before and after migration; run cargo check and tests on supported targets. Inspect actual consumer imports before removing or deprecating exports. No new identifiers or edges admitted; all seven gates remain open.


## B429 — Error export qualification supplement

IC-04/05/06/10 in SHARED-ERROR-PROPAGATION-QUALIFICATION.md constrain FC-120, FC-153 and FC-156. Preserve root MoneyError identity and legacy paths; selective reexports must refer to the owning declaration rather than a duplicate enum. Public error payload types must be reachable by external consumers under each supported feature set. Check coherence and dependency direction before admitting adapters. All four obligations remain unexecuted; no export removal or edge admission.


## B430 — Observed public type identity (source qualification)

Pinned commit `19cc93c59c6255c462c6d475ecda1d590524d1c0`: `rust/crates/common/src/lib.rs` lines 4–18 (blob 73ad8040a697df04af553b24bb660f5b624d1a4a) exposes the current modules and re-exports Money and MoneyError from money. `money.rs` lines 24–47 (blob 26ce98e6c0dde373f2e631422e5a35ef0e399f94) defines MoneyError as a tuple struct with String payload, PlainDecimalError as Invalid/DigitBudget, and measure_plain_decimal with explicit NonZeroUsize budget. Security decimal_cost imports the module types and matches both variants; ABAC exact.rs imports measure_plain_decimal via module and Money via root. Current root and module MoneyError names are the same type by re-export declaration, not a compiled external-consumer proof. Common Cargo.toml lacks a local features section; transitive feature qualification remains open. Preserve public compatibility until independent acceptance and owner ratification. No change to public exports, no new canonical type or module, no Rust execution.
