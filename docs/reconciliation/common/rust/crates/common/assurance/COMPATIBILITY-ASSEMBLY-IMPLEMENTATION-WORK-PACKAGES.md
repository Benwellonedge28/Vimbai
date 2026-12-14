# Batch 181 — Compatibility, assembly and legacy implementation work packages

Design only; inherited pinned source evidence from Batch 126 and subsequent corrective assessments. No fresh retrieval or Rust execution. Preserve old import paths until G5 admission; no new package or reverse dependency.

## FC-104 — `src/compatibility/deprecated_exports.rs`



**Inherited interface:** Inventory deprecated exports by exact old path and signature; retain only qualified aliases; attach migration edition and consumer evidence.

**Implementation change:** Inventory deprecated exports by exact old path and signature; retain only qualified aliases; attach migration edition and consumer evidence. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-104 | `src/compatibility/deprecated_exports.rs` | 1 | 1 |  |  | Legacy and canonical exact operations agree. |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-105 — `src/compatibility/legacy_decimal.rs`



**Inherited interface:** adapt_legacy_decimal(value: f64) -> Result<Lossy<Money>, ConversionError>; never recover claimed original precision.

**Implementation change:** adapt_legacy_decimal(value: f64) -> Result<Lossy<Money>, ConversionError>; never recover claimed original precision. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-105 | `src/compatibility/legacy_decimal.rs` | 4 | 4 | FC-002 |  | Unknown binary approximation cannot be asserted exact original decimal. |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-106 — `src/compatibility/legacy_decimal_text.rs`



**Inherited interface:** parse_legacy_decimal_text(text: &str, budget: &mut WorkBudget) -> Result<Money, ConversionError>; preserve lexical evidence separately.

**Implementation change:** parse_legacy_decimal_text(text: &str, budget: &mut WorkBudget) -> Result<Money, ConversionError>; preserve lexical evidence separately. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-106 | `src/compatibility/legacy_decimal_text.rs` | 5 | 5 | FC-092 |  | 1.00 historical bytes retained separately from value 1. |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-107 — `src/compatibility/legacy_identifier.rs`



**Inherited interface:** adapt_legacy_identifier(text: &str, namespace: &NamespaceId) -> Result<Identifier, ValidationError>; no uniqueness claim.

**Implementation change:** adapt_legacy_identifier(text: &str, namespace: &NamespaceId) -> Result<Identifier, ValidationError>; no uniqueness claim. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-107 | `src/compatibility/legacy_identifier.rs` | 4 | 4 | FC-055 |  | Same legacy label across books remains distinct. |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-108 — `src/compatibility/legacy_payload.rs`



**Inherited interface:** extract_legacy_payload(value: &StructuredValue, key: &str) -> Result<Presence<&StructuredValue>, ValidationError>; explicit input lifetime on return.

**Implementation change:** extract_legacy_payload(value: &StructuredValue, key: &str) -> Result<Presence<&StructuredValue>, ValidationError>; explicit input lifetime on return. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-108 | `src/compatibility/legacy_payload.rs` | 6 | 6 | FC-098 |  | Historical digest verifies original bytes only. |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-109 — `src/compatibility/legacy_rounding.rs`



**Inherited interface:** legacy_round(value: f64, places: usize) -> f64; preserve only qualified presentation parity; authoritative rounding delegates to FC-016.

**Implementation change:** legacy_round(value: f64, places: usize) -> f64; preserve only qualified presentation parity; authoritative rounding delegates to FC-016. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-109 | `src/compatibility/legacy_rounding.rs` | 3 | 3 | FC-016 |  | Tie cases reproduce declared historical mode. |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-110 — `src/compatibility/legacy_timestamp.rs`



**Inherited interface:** adapt_legacy_timestamp(value: f64, policy: &TemporalEdition) -> Result<Lossy<Instant>, TemporalError>; reject nonfinite and out-of-range.

**Implementation change:** adapt_legacy_timestamp(value: f64, policy: &TemporalEdition) -> Result<Lossy<Instant>, TemporalError>; reject nonfinite and out-of-range. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-110 | `src/compatibility/legacy_timestamp.rs` | 4 | 4 | FC-080 |  | Unzoned timestamp cannot silently become UTC. |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-111 — `src/accumulation/mod.rs`

- **Responsibility:** Compose accumulation module family; declare direct children incremental, keyed, merge, ordered, signed_movement, sum.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** incremental, keyed, merge, ordered, signed_movement, sum
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: incremental, keyed, merge, ordered, signed_movement, sum. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `incremental`, `keyed`, `merge`, `ordered`, `signed_movement`, `sum`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-111 | `src/accumulation/mod.rs` | 4 | 7 | FC-069, FC-070, FC-071, FC-072, FC-073, FC-074 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-112 — `src/compatibility/mod.rs`

- **Responsibility:** Compose compatibility module family; declare direct children deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `deprecated_exports`, `legacy_decimal`, `legacy_decimal_text`, `legacy_identifier`, `legacy_payload`, `legacy_rounding`, `legacy_timestamp`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-112 | `src/compatibility/mod.rs` | 7 | 7 | FC-104, FC-105, FC-106, FC-107, FC-108, FC-109, FC-110 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-113 — `src/cryptography/digest/mod.rs`

- **Responsibility:** Compose cryptography/digest module family; declare direct children algorithm, representation, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** algorithm, representation, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: algorithm, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `algorithm`, `representation`, `validation`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-113 | `src/cryptography/digest/mod.rs` | 5 | 5 | FC-084, FC-085, FC-086 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-114 — `src/cryptography/hashing/mod.rs`

- **Responsibility:** Compose cryptography/hashing module family; declare direct children sha256, streaming, verification.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** sha256, streaming, verification
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: sha256, streaming, verification. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `sha256`, `streaming`, `verification`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-114 | `src/cryptography/hashing/mod.rs` | 7 | 7 | FC-088, FC-089 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-115 — `src/cryptography/mod.rs`

- **Responsibility:** Compose cryptography module family; declare direct children digest, hashing.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** digest, hashing
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: digest, hashing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `digest`, `hashing`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-115 | `src/cryptography/mod.rs` | 8 | 8 | FC-113, FC-114 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-116 — `src/encoding/binary/mod.rs`

- **Responsibility:** Compose encoding/binary module family; declare direct children base64, hexadecimal.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** base64, hexadecimal
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: base64, hexadecimal. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `base64`, `hexadecimal`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-116 | `src/encoding/binary/mod.rs` | 3 | 3 | FC-091 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-117 — `src/encoding/canonical/mod.rs`

- **Responsibility:** Compose encoding/canonical module family; declare direct children decimal, integer, ordering, text.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** decimal, integer, ordering, text
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: decimal, integer, ordering, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `decimal`, `integer`, `ordering`, `text`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-117 | `src/encoding/canonical/mod.rs` | 5 | 5 | FC-092, FC-093, FC-094, FC-095 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-118 — `src/encoding/mod.rs`

- **Responsibility:** Compose encoding module family; declare direct children binary, canonical, structured.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** binary, canonical, structured
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: binary, canonical, structured. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `binary`, `canonical`, `structured`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-118 | `src/encoding/mod.rs` | 7 | 7 | FC-116, FC-117, FC-119 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-119 — `src/encoding/structured/mod.rs`

- **Responsibility:** Compose encoding/structured module family; declare direct children extraction, presence, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** extraction, presence, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: extraction, presence, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `extraction`, `presence`, `validation`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-119 | `src/encoding/structured/mod.rs` | 6 | 6 | FC-096, FC-097, FC-098 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-120 — `src/errors/mod.rs`

- **Responsibility:** Compose errors module family; declare direct children arithmetic, compatibility, conversion, representation, resource, temporal, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** arithmetic, compatibility, conversion, representation, resource, temporal, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: arithmetic, compatibility, conversion, representation, resource, temporal, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `arithmetic`, `compatibility`, `conversion`, `representation`, `resource`, `temporal`, `validation`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-120 | `src/errors/mod.rs` | 2 | 2 | FC-046, FC-047, FC-048, FC-049, FC-050, FC-051, FC-052 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-121 — `src/foundation/mod.rs`

- **Responsibility:** Compose foundation module family; declare direct children capabilities, invariants, semantics, types.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** capabilities, invariants, semantics, types
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: capabilities, invariants, semantics, types. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `capabilities`, `invariants`, `semantics`, `types`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-121 | `src/foundation/mod.rs` | 3 | 5 | FC-042, FC-043, FC-044, FC-045 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-122 — `src/monetary/allocation/mod.rs`

- **Responsibility:** Compose monetary/allocation module family; declare direct children proportional, reconciliation, remainder, weighted.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** proportional, reconciliation, remainder, weighted
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: proportional, reconciliation, remainder, weighted. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `proportional`, `reconciliation`, `remainder`, `weighted`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-122 | `src/monetary/allocation/mod.rs` | 8 | 8 | FC-035, FC-036, FC-037, FC-038 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-123 — `src/monetary/arithmetic/mod.rs`

- **Responsibility:** Compose monetary/arithmetic module family; declare direct children addition, comparison, division, multiplication, subtraction.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** addition, comparison, division, multiplication, subtraction
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: addition, comparison, division, multiplication, subtraction. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `addition`, `comparison`, `division`, `multiplication`, `subtraction`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-123 | `src/monetary/arithmetic/mod.rs` | 7 | 7 | FC-027, FC-028, FC-029, FC-030, FC-031 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-124 — `src/monetary/conversion/mod.rs`

- **Responsibility:** Compose monetary/conversion module family; declare direct children exact, loss_detection, quantized.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** exact, loss_detection, quantized
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: exact, loss_detection, quantized. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `exact`, `loss_detection`, `quantized`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-124 | `src/monetary/conversion/mod.rs` | 8 | 8 | FC-032, FC-033, FC-034 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-125 — `src/monetary/mod.rs`

- **Responsibility:** Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** allocation, arithmetic, conversion, representation, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: allocation, arithmetic, conversion, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `allocation`, `arithmetic`, `conversion`, `representation`, `validation`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-125 | `src/monetary/mod.rs` | 9 | 9 | FC-122, FC-123, FC-124, FC-126, FC-127 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-126 — `src/monetary/representation/mod.rs`

- **Responsibility:** Compose monetary/representation module family; declare direct children amount, currency_amount, signed_amount.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** amount, currency_amount, signed_amount
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: amount, currency_amount, signed_amount. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `amount`, `currency_amount`, `signed_amount`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-126 | `src/monetary/representation/mod.rs` | 5 | 5 | FC-024, FC-025, FC-026 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-127 — `src/monetary/validation/mod.rs`

- **Responsibility:** Compose monetary/validation module family; declare direct children amount, currency_compatibility, scale.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** amount, currency_compatibility, scale
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: amount, currency_compatibility, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `amount`, `currency_compatibility`, `scale`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-127 | `src/monetary/validation/mod.rs` | 6 | 6 | FC-039, FC-040, FC-041 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-128 — `src/numeric/approximation/mod.rs`

- **Responsibility:** Compose numeric/approximation module family; declare direct children error_bounds, finite, interpolation, solvers, tolerance, transcendental.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** error_bounds, finite, interpolation, solvers, tolerance, transcendental
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: error_bounds, finite, interpolation, solvers, tolerance, transcendental. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `error_bounds`, `finite`, `interpolation`, `solvers`, `tolerance`, `transcendental`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-128 | `src/numeric/approximation/mod.rs` | 7 | 7 | FC-018, FC-019, FC-020, FC-021, FC-022, FC-023 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-129 — `src/numeric/decimal/mod.rs`

- **Responsibility:** Compose numeric/decimal module family; declare direct children arithmetic, canonical, comparison, parsing, representation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** arithmetic, canonical, comparison, parsing, representation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: arithmetic, canonical, comparison, parsing, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `arithmetic`, `canonical`, `comparison`, `parsing`, `representation`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-129 | `src/numeric/decimal/mod.rs` | 4 | 4 | FC-001, FC-002, FC-003, FC-004, FC-005 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-130 — `src/numeric/fractions/mod.rs`

- **Responsibility:** Compose numeric/fractions module family; declare direct children percentage, ratio, rational.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** percentage, ratio, rational
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: percentage, ratio, rational. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `percentage`, `ratio`, `rational`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-130 | `src/numeric/fractions/mod.rs` | 5 | 5 | FC-008, FC-009, FC-010 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-131 — `src/numeric/integer/mod.rs`

- **Responsibility:** Compose numeric/integer module family; declare direct children checked, conversion.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** checked, conversion
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: checked, conversion. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `checked`, `conversion`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-131 | `src/numeric/integer/mod.rs` | 3 | 3 | FC-006, FC-007 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-132 — `src/numeric/mod.rs`

- **Responsibility:** Compose numeric module family; declare direct children approximation, decimal, fractions, integer, precision, rounding.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** approximation, decimal, fractions, integer, precision, rounding
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: approximation, decimal, fractions, integer, precision, rounding. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `approximation`, `decimal`, `fractions`, `integer`, `precision`, `rounding`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-132 | `src/numeric/mod.rs` | 8 | 8 | FC-128, FC-129, FC-130, FC-131, FC-133, FC-134 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-133 — `src/numeric/precision/mod.rs`

- **Responsibility:** Compose numeric/precision module family; declare direct children context, exactness, representability, scale.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** context, exactness, representability, scale
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: context, exactness, representability, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `context`, `exactness`, `representability`, `scale`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-133 | `src/numeric/precision/mod.rs` | 4 | 4 | FC-011, FC-012, FC-013, FC-014 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-134 — `src/numeric/rounding/mod.rs`

- **Responsibility:** Compose numeric/rounding module family; declare direct children modes, quantization, residual.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** modes, quantization, residual
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: modes, quantization, residual. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `modes`, `quantization`, `residual`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-134 | `src/numeric/rounding/mod.rs` | 4 | 4 | FC-015, FC-016, FC-017 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-135 — `src/primitives/identifiers/mod.rs`

- **Responsibility:** Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** generation, namespace, parsing, representation, validation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: generation, namespace, parsing, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `generation`, `namespace`, `parsing`, `representation`, `validation`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-135 | `src/primitives/identifiers/mod.rs` | 4 | 4 | FC-053, FC-054, FC-055, FC-056, FC-057 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-136 — `src/primitives/mod.rs`

- **Responsibility:** Compose primitives module family; declare direct children identifiers, ranges, sequences, values, versions.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** identifiers, ranges, sequences, values, versions
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: identifiers, ranges, sequences, values, versions. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `identifiers`, `ranges`, `sequences`, `values`, `versions`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-136 | `src/primitives/mod.rs` | 5 | 7 | FC-135, FC-137, FC-138, FC-139, FC-140 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-137 — `src/primitives/ranges/mod.rs`

- **Responsibility:** Compose primitives/ranges module family; declare direct children bounds, intervals.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** bounds, intervals
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: bounds, intervals. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `bounds`, `intervals`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-137 | `src/primitives/ranges/mod.rs` | 4 | 4 | FC-064, FC-065 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-138 — `src/primitives/sequences/mod.rs`

- **Responsibility:** Compose primitives/sequences module family; declare direct children exhaustion, progression, representation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** exhaustion, progression, representation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: exhaustion, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `exhaustion`, `progression`, `representation`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-138 | `src/primitives/sequences/mod.rs` | 4 | 4 | FC-061, FC-062, FC-063 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-139 — `src/primitives/values/mod.rs`

- **Responsibility:** Compose primitives/values module family; declare direct children comparison, presence, typed_value.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** comparison, presence, typed_value
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: comparison, presence, typed_value. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `comparison`, `presence`, `typed_value`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-139 | `src/primitives/values/mod.rs` | 4 | 6 | FC-066, FC-067, FC-068 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-140 — `src/primitives/versions/mod.rs`

- **Responsibility:** Compose primitives/versions module family; declare direct children comparison, progression, representation.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** comparison, progression, representation
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: comparison, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `comparison`, `progression`, `representation`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-140 | `src/primitives/versions/mod.rs` | 4 | 4 | FC-058, FC-059, FC-060 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-141 — `src/temporal/clocks/mod.rs`

- **Responsibility:** Compose temporal/clocks module family; declare direct children contract, supplied, system.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** contract, supplied, system
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: contract, supplied, system. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `contract`, `supplied`, `system`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-141 | `src/temporal/clocks/mod.rs` | 5 | 6 | FC-081, FC-082, FC-083 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-142 — `src/temporal/mod.rs`

- **Responsibility:** Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** civil_date, clocks, duration, instant, interval, offset, parsing
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: civil_date, clocks, duration, instant, interval, offset, parsing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `civil_date`, `clocks`, `duration`, `instant`, `interval`, `offset`, `parsing`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-142 | `src/temporal/mod.rs` | 6 | 7 | FC-075, FC-076, FC-077, FC-078, FC-079, FC-080, FC-141 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-143 — `src/validation/mod.rs`

- **Responsibility:** Compose validation module family; declare direct children numeric, presence, range, resource_budget, text.
- **Inputs:** Child interfaces and approved export register
- **Outputs:** One module namespace with qualified reexports
- **Invariant:** No independent algorithms; private children by default; no glob exports
- **Failure:** Missing or duplicate declaration blocks build qualification
- **Semantic prerequisite:** numeric, presence, range, resource_budget, text
- **Acceptance:** Every direct child declared exactly once; private implementation inaccessible externally

**Inherited interface:** Declare direct children: numeric, presence, range, resource_budget, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default.

**Implementation change:** Declare only these children: `numeric`, `presence`, `range`, `resource_budget`, `text`. Keep implementations private unless a qualified consumer needs access. Reexport the original owning type, not a wrapper with distinct identity. Check old and new imports in Rust compile fixtures; test that unapproved internal symbols cannot be imported. No calculation bodies in assembly.

**Dependency routing:**

| FC-143 | `src/validation/mod.rs` | 5 | 5 | FC-099, FC-100, FC-101, FC-102, FC-103 |  | Every direct child declared exactly once; private implementation inaccessible externally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-144 — `src/clock.rs`

- **Responsibility:** Legacy clock facade
- **Inputs:** Existing clock calls and explicit source
- **Outputs:** Canonical temporal clock result
- **Invariant:** No clock grants ordering authority
- **Failure:** Unsupported clock semantics
- **Semantic prerequisite:** temporal/clocks
- **Acceptance:** Supplied clock replay deterministic

**Inherited interface:** Preserve existing clock exports pending migration; delegate to qualified Clock (FC-081); distinguish clock failure from epoch.

**Implementation change:** Preserve existing clock exports pending migration; delegate to qualified Clock (FC-081); distinguish clock failure from epoch. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-144 | `src/clock.rs` | 1 | 7 |  | FC-141 | Supplied clock replay deterministic |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-145 — `src/currencies.rs`

- **Responsibility:** Legacy currency lookup facade
- **Inputs:** Code and historical context
- **Outputs:** Qualified currency reference or ambiguity
- **Invariant:** No second registry
- **Failure:** Unknown or ambiguous currency
- **Semantic prerequisite:** currency
- **Acceptance:** Reused code cannot merge identities

**Inherited interface:** Preserve currency helpers as adapters to specialist currency registry; unknown code must not silently acquire denomination.

**Implementation change:** Preserve currency helpers as adapters to specialist currency registry; unknown code must not silently acquire denomination. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-145 | `src/currencies.rs` | 1 | 13 |  | FC-167 | Reused code cannot merge identities |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-146 — `src/iso_currencies.rs`

- **Responsibility:** ISO reference compatibility facade
- **Inputs:** Code and edition
- **Outputs:** Versioned reference record
- **Invariant:** ISO subset not universal currency authority
- **Failure:** Unknown edition or code
- **Semantic prerequisite:** currency
- **Acceptance:** Non-ISO currency remains representable

**Inherited interface:** Retain ISO catalogue compatibility view; provenance and edition owned by Currency; no second registry.

**Implementation change:** Retain ISO catalogue compatibility view; provenance and edition owned by Currency; no second registry. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-146 | `src/iso_currencies.rs` | 1 | 13 |  | FC-167 | Non-ISO currency remains representable |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-147 — `src/dates.rs`

- **Responsibility:** Legacy date facade
- **Inputs:** Date text and declared convention
- **Outputs:** Validated temporal value
- **Invariant:** No implicit timezone or calendar
- **Failure:** Ambiguous or invalid date
- **Semantic prerequisite:** temporal; calendar
- **Acceptance:** Unzoned instant rejected

**Inherited interface:** Legacy date functions delegate to validated temporal/calendar primitives; reject impossible dates and invalid offsets.

**Implementation change:** Legacy date functions delegate to validated temporal/calendar primitives; reject impossible dates and invalid offsets. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-147 | `src/dates.rs` | 1 | 12 |  | FC-142, FC-190 | Unzoned instant rejected |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-148 — `src/document_money.rs`

- **Responsibility:** Legacy document amount facade
- **Inputs:** Document numeric text and explicit currency context
- **Outputs:** Exact monetary value or error
- **Invariant:** No independent money type or rounding
- **Failure:** Lossy or ambiguous input
- **Semantic prerequisite:** monetary
- **Acceptance:** Excess precision retained internally

**Inherited interface:** Retain document-money adapter; exact lexical decoding and presence semantics; positive rates; no new FX engine.

**Implementation change:** Retain document-money adapter; exact lexical decoding and presence semantics; positive rates; no new FX engine. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-148 | `src/document_money.rs` | 2 | 2 | FC-408 |  | Excess precision retained internally |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-149 — `src/fx.rs`

- **Responsibility:** Legacy exchange conversion facade
- **Inputs:** Amount and supplied dated rate evidence
- **Outputs:** Exact rational or explicit quantized result
- **Invariant:** No market rate selection or posting authority
- **Failure:** Missing rate or incompatible pair
- **Semantic prerequisite:** currency; monetary
- **Acceptance:** Inverted pair requires explicit orientation

**Inherited interface:** Legacy FX facade delegates to qualified currency and market-data providers; Accounting owns rate selection policy.

**Implementation change:** Legacy FX facade delegates to qualified currency and market-data providers; Accounting owns rate selection policy. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-149 | `src/fx.rs` | 1 | 13 |  | FC-125, FC-167 | Inverted pair requires explicit orientation |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-150 — `src/hash.rs`

- **Responsibility:** Legacy hashing facade
- **Inputs:** Bytes and algorithm version
- **Outputs:** Digest
- **Invariant:** No ledger commitment schema
- **Failure:** Unsupported algorithm
- **Semantic prerequisite:** cryptography
- **Acceptance:** Historical bytes hash unchanged

**Inherited interface:** Legacy digest facade delegates to FC-084–089; preserve historical digest bytes; no Ledger Core chain logic.

**Implementation change:** Legacy digest facade delegates to FC-084–089; preserve historical digest bytes; no Ledger Core chain logic. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-150 | `src/hash.rs` | 1 | 9 |  | FC-115 | Historical bytes hash unchanged |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-151 — `src/ids.rs`

- **Responsibility:** Legacy identifier facade
- **Inputs:** Namespace and identifier input
- **Outputs:** Validated reference
- **Invariant:** No authorization inference
- **Failure:** Invalid or ambiguous identity
- **Semantic prerequisite:** primitives/identifiers
- **Acceptance:** Equal labels in distinct scopes remain distinct

**Inherited interface:** Retain service_id compatibility export; qualify namespace and entropy before authoritative use; no distributed uniqueness claim.

**Implementation change:** Retain service_id compatibility export; qualify namespace and entropy before authoritative use; no distributed uniqueness claim. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-151 | `src/ids.rs` | 1 | 5 |  | FC-135 | Equal labels in distinct scopes remain distinct |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-152 — `src/ledger.rs`

- **Responsibility:** Legacy shared ledger vocabulary facade
- **Inputs:** Existing shared reference types
- **Outputs:** Compatible primitive references
- **Invariant:** No journal validation or commitment
- **Failure:** Unsupported legacy semantics
- **Semantic prerequisite:** primitives; ledger-core external owner
- **Acceptance:** No dependency from Common to ledger-core

**Inherited interface:** Legacy projection only; migrate exact amounts and explicit movement semantics; never authoritative ledger replay.

**Implementation change:** Legacy projection only; migrate exact amounts and explicit movement semantics; never authoritative ledger replay. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-152 | `src/ledger.rs` | 1 | 8 |  | FC-136 | No dependency from Common to ledger-core |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-153 — `src/money.rs`

- **Responsibility:** Legacy Money facade
- **Inputs:** Exact decimal and explicit operation
- **Outputs:** Canonical Money or typed failure
- **Invariant:** One representation; no float fallback
- **Failure:** Unrepresentable or lossy conversion
- **Semantic prerequisite:** monetary
- **Acceptance:** 0.1 plus 0.2 exactly 0.3

**Inherited interface:** Preserve Money and MoneyError identity at crate root; one implementation; migrate checked division and allocation under qualified contracts.

**Implementation change:** Preserve Money and MoneyError identity at crate root; one implementation; migrate checked division and allocation under qualified contracts. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-153 | `src/money.rs` | 2 | 2 | FC-408 |  | 0.1 plus 0.2 exactly 0.3 |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-154 — `src/normal.rs`

- **Responsibility:** Legacy normalization facade
- **Inputs:** Input and explicit normalization policy
- **Outputs:** Normalized value and evidence
- **Invariant:** No silent change of historical bytes
- **Failure:** Unsupported policy
- **Semantic prerequisite:** encoding; validation
- **Acceptance:** Historical lexeme preserved separately

**Inherited interface:** Route normal distribution functions to Statistics, option pricing to Valuation, payload extraction to encoding; preserve qualified aliases.

**Implementation change:** Route normal distribution functions to Statistics, option pricing to Valuation, payload extraction to encoding; preserve qualified aliases. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-154 | `src/normal.rs` | 1 | 8 |  | FC-118, FC-143 | Historical lexeme preserved separately |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-155 — `src/numbers.rs`

- **Responsibility:** Legacy numeric facade
- **Inputs:** Exact numeric operands
- **Outputs:** Exact or certified approximate result
- **Invariant:** No independent arithmetic
- **Failure:** Undefined or nonconvergent operation
- **Semantic prerequisite:** numeric
- **Acceptance:** 1/3 never falsely marked exact

**Inherited interface:** Legacy float presentation only; route exact rounding to FC-016 and locale presentation to Internationalisation.

**Implementation change:** Legacy float presentation only; route exact rounding to FC-016 and locale presentation to Internationalisation. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-155 | `src/numbers.rs` | 5 | 5 | FC-099 |  | 1/3 never falsely marked exact |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.

## FC-156 — `src/lib.rs`

- **Responsibility:** Root module and public API boundary
- **Inputs:** Qualified module declarations and export register
- **Outputs:** Stable reviewed crate API
- **Invariant:** Forbid unsafe; no upward workspace dependency; no blanket reexports
- **Failure:** Unapproved API or dependency blocks release
- **Semantic prerequisite:** All qualified direct modules
- **Acceptance:** Compile-fail test rejects private imports

**Inherited interface:** Keep forbid(unsafe_code), twelve legacy module paths and Money/MoneyError/service_id exports until consumer migration; no new business policy or secret lookup in Common.

**Implementation change:** Keep forbid(unsafe_code), twelve legacy module paths and Money/MoneyError/service_id exports until consumer migration; no new business policy or secret lookup in Common. Add a regression fixture for the inherited acceptance counterexample; compare old and strict routes separately, record intentional differences and block retirement until actual consumers are qualified.

**Dependency routing:**

| FC-156 | `src/lib.rs` | 1 | 1 |  |  | Compile-fail test rejects private imports |

**Completion evidence:** Actual source and call-site inventory, successful Rust compilation and relevant regression results, source/lockfile/test-log digests and reviewer admission. Pending.
