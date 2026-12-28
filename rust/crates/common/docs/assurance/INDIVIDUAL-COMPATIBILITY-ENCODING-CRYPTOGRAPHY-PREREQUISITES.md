# Batch 163 — Compatibility, encoding and cryptography

Fresh source: rust/crates/common/src/hash.rs at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob d594ca880ce8314235789b428afc40426067b420. Existing sha256_hex returns lowercase hexadecimal, copies the entire input, pads in memory and computes bit length with unchecked multiplication. Existing tests contain four known vectors and a changed-byte comparison. Preserve the export; qualify streaming, checked length and resource failure before migration. Digest equality is not authenticity. No Rust execution.

## FC-104 — canonical owner

Original: | FC-104 `src/compatibility/deprecated_exports.rs` | canonical owner → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for canonical owner; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Resolve each deprecated export individually; preserve signature and historical behaviour until consumer migration is approved.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-114 — sha256

Original: | FC-114 `src/cryptography/hashing/mod.rs` | sha256 → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for sha256; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

FC-087 owns compression/digest algorithm; FC-088 owns streaming state; assembly only.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-116 — base64

Original: | FC-116 `src/encoding/binary/mod.rs` | base64 → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for base64; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

FC-090 owns alphabet, padding and strict decoding; assembly only.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-150 — cryptography

Original: | FC-150 `src/hash.rs` | cryptography → provider candidate: FC-115 src/cryptography/mod.rs | 103 | Bind exact export of FC-115 `src/cryptography/mod.rs`; prove cryptography semantics with valid and invalid input; compile consumer with declared features. |

FC-087 and FC-088 candidate providers; preserve sha256_hex lowercase output; checked length and bounded streaming; do not duplicate compression.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-154 — encoding

Original: | FC-154 `src/normal.rs` | encoding → provider candidate: FC-118 src/encoding/mod.rs | None | Bind exact export of FC-118 `src/encoding/mod.rs`; prove encoding semantics with valid and invalid input; compile consumer with declared features. |

FC-096/097/098 candidate extraction, presence and validation; do not silently substitute empty payload for missing data.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-405 — specifications/RESOURCE-AND-FAILURE-MODEL.md

Original: | FC-405 `benches/encoding.rs` | specifications/RESOURCE-AND-FAILURE-MODEL.md → design evidence: common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Measure input size, allocation, cancellation and rejection independently.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-405 — qualified encoding interfaces

Original: | FC-405 `benches/encoding.rs` | qualified encoding interfaces → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for qualified encoding interfaces; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Bind exact FC-090–098 interfaces and editions before benchmarking.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-412 — Common ownership register

Original: | FC-412 `specifications/CANONICAL-ENCODING.md` | Common ownership register → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for Common ownership register; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Common owns canonical primitives; Wire owns protocol framing; Ledger Core owns ledger record schema.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-412 — applicable FC contracts

Original: | FC-412 `specifications/CANONICAL-ENCODING.md` | applicable FC contracts → owner review: Exact interface or artifact binding required | None | Approve owner and exact interface for applicable FC contracts; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Bind FC-092–095 and framing rules; distinguish canonical bytes from original historical bytes.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-417 — conformance/PORTABLE-CONFORMANCE.md

Original: | FC-417 `test_vectors/compatibility/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Versioned compatibility positive and negative vectors; include historical editions.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-417 — test_vectors/manifest.json

Original: | FC-417 `test_vectors/compatibility/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

FC-419: digest fixture bytes and record schema edition; reject missing or mismatched entries.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-418 — conformance/PORTABLE-CONFORMANCE.md

Original: | FC-418 `test_vectors/cryptographic/vectors.json` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Versioned cryptographic positive and negative vectors; include historical editions.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-418 — test_vectors/manifest.json

Original: | FC-418 `test_vectors/cryptographic/vectors.json` | test_vectors/manifest.json → verification artifact candidate: FC-419 test_vectors/manifest.json | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

FC-419: digest fixture bytes and record schema edition; reject missing or mismatched entries.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-424 — conformance/PORTABLE-CONFORMANCE.md

Original: | FC-424 `tests/compatibility/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Independent compatibility oracle; test malformed input and resource exhaustion.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-424 — tests/conformance.rs

Original: | FC-424 `tests/compatibility/cases.rs` | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

FC-426: register cases once, retain execution evidence and target features.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-429 — conformance/PORTABLE-CONFORMANCE.md

Original: | FC-429 `tests/cryptography/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Independent cryptography oracle; test malformed input and resource exhaustion.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-429 — tests/conformance.rs

Original: | FC-429 `tests/cryptography/cases.rs` | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

FC-426: register cases once, retain execution evidence and target features.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-431 — conformance/PORTABLE-CONFORMANCE.md

Original: | FC-431 `tests/encoding/cases.rs` | conformance/PORTABLE-CONFORMANCE.md → design evidence: common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md | None | Bind exact normative clause and edition to consumer; resolve contradictions and record approval; no production import. |

Independent encoding oracle; test malformed input and resource exhaustion.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## FC-431 — tests/conformance.rs

Original: | FC-431 `tests/encoding/cases.rs` | tests/conformance.rs → verification artifact candidate: FC-426 tests/conformance.rs | None | Bind fixture to consumer invariant; execute positive, negative and resource-failure cases; retain versioned results; no production import. |

FC-426: register cases once, retain execution evidence and target features.

Acceptance: approve exact interface or normative edition, execute positive and negative vectors and resource failure tests; preserve historical bytes and consumer compatibility. Open; no dependency admission.

## Reference checks

2056 Python hashlib streaming versus one-shot comparisons across 257 lengths and eight chunk sizes passed. Same library on both sides; not independent algorithm validation or Rust verification. Cumulative 151/312 individually assessed; all open.
