//! Taking a one-time code to the person it belongs to, by text message or by email.
//!
//! Vimbai does not speak to a phone company or a mail server itself. It hands the message to a gateway the operator runs
//! next to the engine, which holds the account with the phone or mail provider. Two settings name it:
//! `VIMBAI_MESSAGE_GATEWAY_URL` and `VIMBAI_MESSAGE_GATEWAY_SECRET`. Each message is signed with the secret, the way a
//! webhook is, so the gateway can refuse one that did not come from the engine.
//!
//! Without a gateway nothing is sent, and whoever asked is told so. A code is never written to a log, an audit record or an
//! answer from here.

use serde_json::json;
use webhooks::webhooks::{signature, Sender};

use crate::outbound::PlainHttp;

/// Where the gateway listens.
pub const GATEWAY_URL: &str = "VIMBAI_MESSAGE_GATEWAY_URL";

/// What the messages to it are signed with.
pub const GATEWAY_SECRET: &str = "VIMBAI_MESSAGE_GATEWAY_SECRET";

/// The header the signature travels in.
pub const SIGNATURE: &str = "X-Vimbai-Signature";

/// One message: a code, whom it goes to, and what it is for.
pub struct Message {
    /// `sms` or `email`.
    pub channel: &'static str,
    /// The phone number or the email address.
    pub to: String,
    /// `second_factor` or `password_reset`, so a gateway can word its message.
    pub purpose: &'static str,
    pub code: String,
    pub expires_in_minutes: i64,
}

/// The gateway the operator set up.
pub struct Gateway {
    url: String,
    secret: String,
}

impl Gateway {
    /// The gateway in the settings; none when either setting is missing or empty.
    pub fn configured() -> Option<Self> {
        let setting = |name: &str| {
            std::env::var(name)
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        Some(Self {
            url: setting(GATEWAY_URL)?,
            secret: setting(GATEWAY_SECRET)?,
        })
    }

    /// Hand one message over. It counts as sent only when the gateway answers with a success.
    pub async fn send(self, message: Message) -> Result<(), String> {
        tokio::task::spawn_blocking(move || self.hand_over(&PlainHttp, &message))
            .await
            .map_err(|_| "the message could not be handed over".to_string())?
    }

    fn hand_over(&self, sender: &dyn Sender, message: &Message) -> Result<(), String> {
        let body = json!({
            "channel": message.channel,
            "to": message.to,
            "purpose": message.purpose,
            "code": message.code,
            "expires_in_minutes": message.expires_in_minutes,
        })
        .to_string();
        let headers = [
            ("Content-Type".to_string(), "application/json".to_string()),
            (SIGNATURE.to_string(), signature(&self.secret, &body)),
        ];
        match sender.post(&self.url, &body, &headers)? {
            200..=299 => Ok(()),
            code => Err(format!("the message gateway answered {code}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    type Posted = (String, Vec<(String, String)>);

    struct Answers(u16, Mutex<Vec<Posted>>);

    impl Sender for Answers {
        fn post(
            &self,
            _url: &str,
            body: &str,
            headers: &[(String, String)],
        ) -> Result<u16, String> {
            self.1
                .lock()
                .expect("the list")
                .push((body.to_string(), headers.to_vec()));
            Ok(self.0)
        }
    }

    fn message() -> Message {
        Message {
            channel: "sms",
            to: "+263771234567".to_string(),
            purpose: "second_factor",
            code: "012345".to_string(),
            expires_in_minutes: 5,
        }
    }

    #[test]
    fn a_message_is_signed_and_counts_as_sent_only_when_it_is_accepted() {
        let gateway = Gateway {
            url: "http://gateway.test/messages".to_string(),
            secret: "between us".to_string(),
        };
        let accepts = Answers(202, Mutex::default());
        gateway
            .hand_over(&accepts, &message())
            .expect("a message that was accepted");
        let (body, headers) = accepts.1.lock().expect("the list").remove(0);
        assert!(body.contains("\"code\":\"012345\""), "{body}");
        assert!(headers.contains(&(SIGNATURE.to_string(), signature("between us", &body))));

        for refused in [302, 401, 500] {
            let why = gateway
                .hand_over(&Answers(refused, Mutex::default()), &message())
                .expect_err("a message that was refused");
            assert!(!why.contains("012345"), "a reason never holds the code");
        }
    }
}
