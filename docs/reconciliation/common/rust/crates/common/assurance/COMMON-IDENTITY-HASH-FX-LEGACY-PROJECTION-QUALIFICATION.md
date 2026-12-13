# Batch 216 — Identity, hashing, FX and legacy projection qualification
Frozen Common architecture; Accounting independent; Ledger Core authoritative. Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7.

| Provider / blob | Observed evidence | Required acceptance |
|---|---|---|
| ids.rs / 15163aa4bfbf170f18c5845733a2be5b1c3f4512 | 15–21 process-local relaxed atomic sequence and zero fallback | qualify collision handling across restarts, concurrent processes and offline devices; distinguish clock failure; replay persisted identifiers rather than regenerate |
| hash.rs / d594ca880ce8314235789b428afc40426067b420 | 27–28 whole-input copy and unchecked bit length | known SHA-256 vectors, chunk partition invariance, checked length, bounded memory, cancellation; preserve existing digest bytes |
| fx.rs / dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18 | 65 difference; 70 restatement; 100 adjustment; 122 gap; 300 effective rate; 321 latest | exact signed difference; positive rates; missing and conflicting observations; effective date and provenance; no invented rate; qualify division and rounding before migration |
| ledger.rs / 59a910da33250918945d6c4d50e9ce5c8f9facb4 | 21 f64 ingestion; 43–50 defaults; 51 linear party lookup | exact lexemes, reject malformed evidence on strict path, stable first-seen order, bounded aggregation; projection only, no posting or hash-chain ownership |

## Entry and rejection conditions
Qualify existing identifier and temporal contracts first; then streaming hash and exact Money/wire prerequisites; then FX and legacy projection compatibility. Reject admission if collision policy, digest parity, rate provenance, monetary conservation or resource bounds lack evidence. Preserve public legacy adapters until migration is qualified. No new contracts, dependencies or source changes. No Rust tests executed; selected lexical inspection only; all gates open.

- `common/rust/crates/common/assurance/CANONICAL-IDENTITY-EVIDENCE-CLOSURE.md` SHA-256 `4378dfe6c1bbd5a2db9f35588cd849e21ef45874611b2ba07cb97eb832d03c10`
- `common/rust/crates/common/assurance/COLLECTIVE-CONSUMER-IDENTITY-SOURCE-INVENTORY.md` SHA-256 `bd3e2a434f8e70860f6f895473c3091c46a3c12b96ae6970a4b8c43c523f1546`
- `common/rust/crates/common/assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md` SHA-256 `d4eb7bd1af205397218f9d087d997f8ee2e49dc9b249a5e46722eff8914a3df9`
- `common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md` SHA-256 `5b51609b6340af3704d2822cc9a1e253c61c9cf936db7ca045cb63397a5a2927`
- `common/rust/crates/common/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md` SHA-256 `abf055ea8fa787e69ac6389c5b8e38f08c8697c1b56ccddcc6a0ca0c49cee030`
- `common/rust/crates/common/assurance/INDIVIDUAL-COMPATIBILITY-ENCODING-CRYPTOGRAPHY-PREREQUISITES.md` SHA-256 `5b77b34f37f05697eed930cac64564c7cfb855f1a426088715c20adce9498bf8`
- `common/rust/crates/common/assurance/INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md` SHA-256 `ad52452e17ebb6d44a795ccd60774a774558928a0d1c8ee1db7d089859bb3916`
- `common/rust/crates/common/assurance/LOSSLESS-WIRE-REPRESENTATION-QUALIFICATION.md` SHA-256 `f6326c688465228e669de075f75c4b60a0cb97b118fc4a51431e822d0d683051`
- `common/rust/crates/common/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` SHA-256 `422d0292b4af79fd648fc6865d10ebc1b5d9ac5a939f4fa3e970d5bc6b46f400`
- `common/rust/crates/common/assurance/MARKET-VALUATION-INTERFACE-CLOSURE.md` SHA-256 `f27118a775bb104b095f6000cb7d026fcba3b627cf9dc33b461105817196180e`
- `common/rust/crates/common/assurance/MARKET-VALUATION-SIGNATURE-RECONCILIATION.md` SHA-256 `30da516a3f2be1f339d0de1b967954fe21de8e78b460e8edae991e4b559c776c`
- `common/rust/crates/common/assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md` SHA-256 `fe7938188e5091a536080ad92d0e1ab9803ecdce2cca5924b932113961dc8c52`
- `common/rust/crates/common/assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md` SHA-256 `b77bc9e3213e870c7e90022160b9058b6d6d6148f0a0b0424058ee2c650eb4a1`