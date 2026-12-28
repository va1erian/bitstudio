//! The messages between the page and a worker: an array of what it is and its body.

use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{MessageEvent, MessagePort};

pub(crate) enum Message {
    /// What changed in the files, as [`crate::wire`] has it.
    Files(Vec<u8>),
    /// Something that the program says.
    Said(Vec<u8>),
    /// To a worker: finish. From one: it has.
    End,
    /// From a worker: sound comes through here.
    Speaker(MessagePort),
    /// From a worker: it broke off with this panic.
    Died(String),
}

impl Message {
    /// The message and what goes with it instead of being copied.
    pub(crate) fn pack(self) -> (Array, Array) {
        let bytes = |bytes: &[u8]| {
            let body = Uint8Array::from(bytes);
            let buffer = JsValue::from(body.buffer());
            (JsValue::from(body), Some(buffer))
        };
        let (kind, (body, moved)) = match self {
            Message::Files(changes) => ("files", bytes(&changes)),
            Message::Said(said) => ("said", bytes(&said)),
            Message::End => ("end", (JsValue::UNDEFINED, None)),
            Message::Speaker(port) => ("speaker", (port.clone().into(), Some(port.into()))),
            Message::Died(why) => ("died", (why.into(), None)),
        };
        (
            Array::of2(&kind.into(), &body),
            moved.iter().collect::<Array>(),
        )
    }

    /// Reads an event. Something that is no message is none.
    pub(crate) fn unpack(event: &MessageEvent) -> Option<Message> {
        let array = event.data().dyn_into::<Array>().ok()?;
        let body = array.get(1);
        let bytes = || body.dyn_ref::<Uint8Array>().map(Uint8Array::to_vec);
        Some(match array.get(0).as_string()?.as_str() {
            "files" => Message::Files(bytes()?),
            "said" => Message::Said(bytes()?),
            "end" => Message::End,
            "speaker" => Message::Speaker(body.dyn_into().ok()?),
            "died" => Message::Died(body.as_string()?),
            _ => return None,
        })
    }
}
