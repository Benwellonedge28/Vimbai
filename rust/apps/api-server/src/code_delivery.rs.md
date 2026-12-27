# code_delivery.rs

## As built, 2026-12-27

Takes a one-time code to the person it belongs to. Vimbai hands the message to a gateway the operator runs next to the engine; that gateway holds the account
with the phone or mail provider. `VIMBAI_MESSAGE_GATEWAY_URL` names it and `VIMBAI_MESSAGE_GATEWAY_SECRET` signs the messages.

The gateway is sent a JSON body with `channel` (`sms` or `email`), `to`, `purpose` (`second_factor` or `password_reset`), `code` and `expires_in_minutes`. The
header `X-Vimbai-Signature` holds the HMAC-SHA256 of the body in hexadecimal. It answers with a 2xx status when it has taken the message.

| Rule | Where it is tested |
| --- | --- |
| A message is signed, counts as sent only on a 2xx answer, and a reason never holds the code | `a_message_is_signed_and_counts_as_sent_only_when_it_is_accepted` |
| Without both settings nothing is sent, and the caller is told | `a_code_goes_to_the_person_and_to_nobody_else` in `rust/apps/api-server/tests/code_delivery_http.rs` |

**Known limit:** the engine has no TLS client (see [outbound.rs](outbound.rs.md)), so the gateway has to be reached over `http` on the same machine or a private
network. An `https` address is refused with that reason.
