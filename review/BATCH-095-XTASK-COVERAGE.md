# Batch 095: xtask gap closed at the pinned source

Designed after reading each corresponding file at the same pin as Batch 094. Static findings alone do not establish runtime or a passing candidate. All runtime checks NotRun.

| Type | Verified pinned paths | Companions before | Added | After |
|---|---:|---:|---:|---:|
| xtask production source | 33 | 6 | 27 | 33 |
| xtask integration test source | 18 | 2 | 16 | 18 |
| All Rust under rust/ | 1,201 | 957 | 43 | 1,000 |

201 exact-path gaps remain in other modules. A path companion is not production readiness. A source-read companion for this batch records the observed implementation, preservation constraint and acceptance test. It does not imply the case executed.

The important distinction: a repository lint can catch unreachable code, a missing route declaration or a malformed preflight manifest. None of these checks substitute for compiled feature coverage, running route authorization, Android process-death recovery or exact ledger proof. In particular, generated API specs preserve addresses and existing evidence warnings; they do not invent runtime response or effect support.

| Added companion | Verified source identity |
|---|---|
| [rust/xtask/src/app_calls.rs.md](../rust/xtask/src/app_calls.rs.md) | `348d0cd0ad590da5ce54b7edcbd28554c053f072` |
| [rust/xtask/src/business_words.rs.md](../rust/xtask/src/business_words.rs.md) | `1cbebc46ca20471d91430919afe8aff924680ead` |
| [rust/xtask/src/crates.rs.md](../rust/xtask/src/crates.rs.md) | `42445495db104f2b152b2feab81a519b7ad07392` |
| [rust/xtask/src/deploy.rs.md](../rust/xtask/src/deploy.rs.md) | `a4f96110bc13829c6e2fb1be56e9ce6017a606df` |
| [rust/xtask/src/flutter.rs.md](../rust/xtask/src/flutter.rs.md) | `b96bffc9ee7265be1ef5dd7843059043ed969c3f` |
| [rust/xtask/src/gateway.rs.md](../rust/xtask/src/gateway.rs.md) | `aee9ea930353262350e465d889a20bf7b4a83be5` |
| [rust/xtask/src/images.rs.md](../rust/xtask/src/images.rs.md) | `cf581eed3ec4e622ff43adefe170e3c0b938bc06` |
| [rust/xtask/src/lib.rs.md](../rust/xtask/src/lib.rs.md) | `357c92e5bf738f73a7daa7ee10a0a6a5d53a38ca` |
| [rust/xtask/src/main.rs.md](../rust/xtask/src/main.rs.md) | `088a1f1cb0dda586856de54e8be842cb56e71e24` |
| [rust/xtask/src/makefile.rs.md](../rust/xtask/src/makefile.rs.md) | `730790b50f02e18c8084e20707de601c8595cdd4` |
| [rust/xtask/src/manifests.rs.md](../rust/xtask/src/manifests.rs.md) | `120507b5e97e18717a4940ae3392f377de803305` |
| [rust/xtask/src/preflight.rs.md](../rust/xtask/src/preflight.rs.md) | `366e624a99aa46547b31c1840f55faabb59d6cac` |
| [rust/xtask/src/published.rs.md](../rust/xtask/src/published.rs.md) | `0a6187dbe6775e853f6619618fdafdae059cbf0e` |
| [rust/xtask/src/reachability.rs.md](../rust/xtask/src/reachability.rs.md) | `5d113488ae9a3a8ecd8763dc43dfa96170bd0688` |
| [rust/xtask/src/repository.rs.md](../rust/xtask/src/repository.rs.md) | `bcc0b0c0b551d75eafc72e7be9b52cba3cbbd377` |
| [rust/xtask/src/servers.rs.md](../rust/xtask/src/servers.rs.md) | `d888b052187155cb770b5b48ea0e02eb22c3bd75` |
| [rust/xtask/src/vocabulary.rs.md](../rust/xtask/src/vocabulary.rs.md) | `7919f7f207c3efcbd96965158a1a76ea3a5c8c62` |
| [rust/xtask/src/readme.rs.md](../rust/xtask/src/readme.rs.md) | `6c653d8ba8113d77a92904bcb23ac34bc7f5ec6c` |
| [rust/xtask/src/catalog.rs.md](../rust/xtask/src/catalog.rs.md) | `4f14935bd141d66b0fa3179dfa3ffa4664348feb` |
| [rust/xtask/src/domains.rs.md](../rust/xtask/src/domains.rs.md) | `1be1d04582085adb0fa168f5b964566448bca0c4` |
| [rust/xtask/src/openapi.rs.md](../rust/xtask/src/openapi.rs.md) | `2e9d86b77f6d8cfd2708c1f12898cabef9f4ca20` |
| [rust/xtask/src/runbook.rs.md](../rust/xtask/src/runbook.rs.md) | `46647031f7b3e2be86d0d1caeb94144e59a90f32` |
| [rust/xtask/src/wiring.rs.md](../rust/xtask/src/wiring.rs.md) | `a007ce34f8f4b8b5c28e61af45222975dd86452d` |
| [rust/xtask/src/settings.rs.md](../rust/xtask/src/settings.rs.md) | `3a1eba9fde6521da52316325223a9c372d534fdd` |
| [rust/xtask/src/boundaries.rs.md](../rust/xtask/src/boundaries.rs.md) | `9c96357bd8294aba42cd2bfe059c5a0305e7880c` |
| [rust/xtask/src/single_source.rs.md](../rust/xtask/src/single_source.rs.md) | `edabd5bf95818770de86e62eaa74bb15bb40dd6c` |
| [rust/xtask/src/book_policy.rs.md](../rust/xtask/src/book_policy.rs.md) | `866c37014eb269771f05d450e91121b7488f7bba` |
| [rust/xtask/tests/app_addresses.rs.md](../rust/xtask/tests/app_addresses.rs.md) | `629d85c609833182024781013283d510b2ced5e6` |
| [rust/xtask/tests/catalog_is_current.rs.md](../rust/xtask/tests/catalog_is_current.rs.md) | `9ffe1b58b8604cbe58fc7628ea578dfbd0b21e80` |
| [rust/xtask/tests/contracts_cover_every_address.rs.md](../rust/xtask/tests/contracts_cover_every_address.rs.md) | `9525b9ba28534914db6d916e943c1f641d05e2e7` |
| [rust/xtask/tests/dependency_rules.rs.md](../rust/xtask/tests/dependency_rules.rs.md) | `5e3aba7bb887273c8b853cd78eded5f46a0f52fd` |
| [rust/xtask/tests/deploy_rollout.rs.md](../rust/xtask/tests/deploy_rollout.rs.md) | `4e065cbd0755de9f4746ae057ab8b022613cbe3f` |
| [rust/xtask/tests/domain_docs.rs.md](../rust/xtask/tests/domain_docs.rs.md) | `597dca898e57b342e9c8d235ae5dabcc66afa7f1` |
| [rust/xtask/tests/env_settings.rs.md](../rust/xtask/tests/env_settings.rs.md) | `9945afb470a44d1cb710991cbdc923b104ebbfbd` |
| [rust/xtask/tests/flutter_migration.rs.md](../rust/xtask/tests/flutter_migration.rs.md) | `11f13c4e29ecfacc671f4292cfa562ceed518233` |
| [rust/xtask/tests/gateway_addresses.rs.md](../rust/xtask/tests/gateway_addresses.rs.md) | `641b64e5e22d021e79aea598d5f618d7d400a28d` |
| [rust/xtask/tests/image_claims.rs.md](../rust/xtask/tests/image_claims.rs.md) | `154979e7ebf1c6f7cf75d1d61656db33fee9c021` |
| [rust/xtask/tests/openapi_owners.rs.md](../rust/xtask/tests/openapi_owners.rs.md) | `c84ec2dc89ec673af8f4c80157b7372e7c1f3b3e` |
| [rust/xtask/tests/repository_rules.rs.md](../rust/xtask/tests/repository_rules.rs.md) | `3082c6402b169abca0c2ea4ca4402be28ea11d4a` |
| [rust/xtask/tests/standing_rules.rs.md](../rust/xtask/tests/standing_rules.rs.md) | `3e2e7da1c410c697fe4b6b43173b87018f765fbc` |
| [rust/xtask/tests/store_config.rs.md](../rust/xtask/tests/store_config.rs.md) | `7f76ab4456a2443af156303c19be48937dc66924` |
| [rust/xtask/tests/workflow_references.rs.md](../rust/xtask/tests/workflow_references.rs.md) | `8c8b3b54897ecf1c0d881bd0b1c0d1528bf4692c` |
| [rust/xtask/tests/workspace_membership.rs.md](../rust/xtask/tests/workspace_membership.rs.md) | `392b5182d665e6f3ef5b173038ed20d1aa18ac82` |
