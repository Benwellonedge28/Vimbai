

# Batch 396 continuation checkpoint

Codex prepared this local draft under AGENTS.md section 8 after confirming the clean pinned main revision `0801fdb6807c99f985a6a8ace878cf9de42345c6` with a fast-forward pull. The draft continues the exact Batch 395 archive, including the accepted ADR-010 governance for attached Books. Open pull requests 92 and 93 reviewed for this group concern dependency updates.

| Primary source | Work-package supplement | Readiness |
|---|---|---|
| `gateway/go/main.go` | [Supplement](../../docs/architecture/book-sync-at-scale.md) | D2 candidate |
| `rust/crates/platform/identity/src/claims.rs` | [Supplement](../../docs/architecture/book-access-and-navigation.md) | D2 candidate |

The isolated mapper specifies claim shape, exact scope, signed time window and internal error precedence. Its D4 scope begins at the verified duplicate-free input. The Go and Rust forwarding profiles remain D2. They depend on signed credential and key custody approval, a qualified upstream and verified engine transaction admission. The proposed hosted, direct and local interfaces still require signed-token integration evidence.

Executed 21 synthetic reference fixtures. Archive checks cover prior hashes, entry CRC, append-only Markdown, new links and all 18 AGENTS.md sections in each supplement. No Vimbai runtime tests or preflight ran. The repository was unchanged. No PR or freeze.

The next dependency group is signed-token issuer and verifier integration, followed by qualified mount dispatch and the provider's live session and membership evidence.
