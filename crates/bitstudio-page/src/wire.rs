//! The form in which data crosses from one worker to another.

use serde::{Serialize, de::DeserializeOwned};

/// The bytes that stand for `value`.
///
/// # Errors
///
/// When it is of a kind that has none.
pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    let bytes = bincode::serde::encode_to_vec(value, bincode::config::standard());
    bytes.map_err(|error| format!("cannot be sent: {error}"))
}

/// What `bytes` stand for.
///
/// # Errors
///
/// When they stand for no `T`.
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    let read = bincode::serde::decode_from_slice(bytes, bincode::config::standard());
    match read {
        Ok((value, length)) if length == bytes.len() => Ok(value),
        Ok(_) => Err("cannot be read: something follows".into()),
        Err(error) => Err(format!("cannot be read: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_encoded_comes_back() {
        let value = (String::from("é"), vec![1_u8, 2], Some(-3_i32));
        let bytes = encode(&value).unwrap();
        assert_eq!(decode::<(String, Vec<u8>, Option<i32>)>(&bytes), Ok(value));
    }

    #[test]
    fn other_bytes_are_refused() {
        assert!(decode::<String>(&[5, b'a']).is_err());
        assert!(decode::<u8>(&[1, 2]).is_err());
        // A length that no memory has room for.
        assert!(decode::<Vec<u64>>(&[253, 255, 255, 255, 255, 255, 255, 255, 127]).is_err());
    }
}
