# own_currency.rs

## As built, 2026-12-27

Money that a Book adds at `POST /currencies` and that no state issues. The request says its `kind`.

| Kind | What else is needed |
| --- | --- |
| `local`, `complementary`, `mutual_credit`, `cooperative`, `private` | `community`, the group that keeps it |
| `time_based` | `community`, and `minutes`, how much work one unit stands for |
| `native` | `network`. For six well-known networks the name and decimal places are known; for others they are asked for |
| `token` | `network` and `contract` |
| `stablecoin`, `wrapped` | `network`, `contract`, and `follows`, the code of the money it keeps pace with |

| Rule | Where it is tested |
| --- | --- |
| The money gets an identity made of the group, or of the network and contract | `a_community_may_keep_money_of_its_own`, `a_token_is_known_by_its_contract_and_is_never_the_dollar` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| No rate is assumed, also not for a stablecoin | Same tests |
| A code of the world's list cannot be used, and a name or decimal places that are missing are asked for | `a_community_may_keep_money_of_its_own`, same file |

A Book keeps one money per code, so the same token on a second network needs another code. The app can add the money of a group; it has no screen for digital
money, and it cannot read amounts with more than six decimal places.
