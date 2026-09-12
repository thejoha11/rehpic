//![Atbash](https://en.wikipedia.org/wiki/Atbash) is a simple cipher that reverses the alphabet so
//!that A becomes Z, B becomes Y and so on. This module contains functions to encrypt & decrypt
//!Atbash ciphers.

use crate::*;

///Encrypt plaintext using Atbash.
///
///Substitutes every letter with its opposite in the alphabet. For example, "Hello"
///becomes "Svool".
pub fn encrypt(text: &str) -> Result<String, Box<dyn Error>> {
    if !text.is_ascii() {
        return Err("String must be ASCII".into());
    }
    let ciphertext = text
        .chars()
        .map(|c| match c {
            'a'..='z' => (b'a' + 25 - (c as u8 - b'a')) as char,
            'A'..='Z' => (b'A' + 25 - (c as u8 - b'A')) as char,
            _ => c,
        })
        .collect();
    Ok(ciphertext)
}

///Decrypt Atbash ciphers into plaintext.
///
///Atbash ciphers are reversible meaning that running encrypt on the ciphertext will decrypt it.
///The decrypt function does exactly that internally. This is why simplie calling encrypt again also
///works.
pub fn decrypt(text: &str) -> Result<String, Box<dyn Error>> {
    encrypt(text)
}
/*
=====Tests=====
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_test() {
        let text = encrypt("Moin! Wie gehts?");
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("Nlrm! Drv tvsgh?"));
    }

    #[test]
    fn decrypt_test() {
        let text = decrypt("Nlrm! Drv tvsgh?");
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("Moin! Wie gehts?"));
    }
}
