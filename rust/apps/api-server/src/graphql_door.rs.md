# graphql_door.rs

## As built, 2026-12-27

Carries each request of the GraphQL door ([graphql.rs](../../../crates/platform/integrations/src/graphql.rs.md)) to the address of the engine that answers it,
with the headers of the caller. The rules of that address hold: who is asking, which Book, and whether the Book protects its journal.

| Rule | Where it is tested |
| --- | --- |
| A refusal of the address is an error of the field, and never a success | `an_empty_book_answers_nothing_made_up` in `rust/apps/api-server/tests/graphql_http.rs` |
| Another person's inbox is refused here as it is at its own address | the same test |
| A posting made here is the ledger's own | `what_is_changed_here_is_what_is_read_here` in the same file |

One address may answer 64 MB at most, so a query over a very large Book has to name a period or a limit.

**Known limit:** a Book that protects its journal has its checks at the addresses this door calls, but no test walks a protected Book through this door.
