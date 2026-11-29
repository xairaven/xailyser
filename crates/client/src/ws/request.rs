use common::compression::compress;
use common::messages::Request;
use tungstenite::protocol::CloseFrame;
use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::{Bytes, Message, Utf8Bytes};

#[derive(Debug)]
pub enum UiClientRequest {
    Request(Request),
    CloseConnection,
    Ping,
}

impl UiClientRequest {
    pub fn into_message(self, is_compression_enabled: bool) -> Result<Message, String> {
        match self {
            Self::Request(request) => {
                let serialized =
                    serde_json::to_string(&request).map_err(|err| err.to_string())?;

                if is_compression_enabled {
                    let compressed =
                        compress(&serialized).map_err(|err| err.to_string())?;
                    Ok(Message::Binary(Bytes::from(compressed)))
                } else {
                    Ok(Message::text(serialized))
                }
            },
            Self::CloseConnection => {
                let message = Message::Close(Some(CloseFrame {
                    code: CloseCode::Normal,
                    reason: Utf8Bytes::default(),
                }));
                Ok(message)
            },
            Self::Ping => Ok(Message::Ping(Bytes::new())),
        }
    }
}
