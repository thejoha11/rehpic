//![Atbash](https://en.wikipedia.org/wiki/Atbash) is a simple cipher that reverses the alphabet so
//!that A becomes Z, B becomes Y and so on. This module contains functions to encrypt & decrypt
//!Atbash ciphers.

use crate::*;

///Encrypt plaintext using Atbash.
///
///Substitutes every letter with its opposite in the alphabet. For example, "Hello"
///becomes "svool".
pub fn encrypt(mut text: String) -> Result<String, Box<dyn Error>> {
    text = get_as_u8(text)?
        .iter_mut()
        .map(|c| {
            if *c <= 26 {
                *c = 26 - *c;
                return ALPHABET[*c as usize];
            } else {
                return *c as char;
            }
        })
        .into_iter()
        .collect();
    Ok(text)
}

///Decrypt Atbash ciphers into plaintext.
///
///Atbash ciphers are reversible meaning that running encrypt on the ciphertext will decrypt it.
///The decrypt function does exactly that internally. This is why simplie calling encrypt again also
///works.
pub fn decrypt(text: String) -> Result<String, Box<dyn Error>> {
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
        let text = encrypt(String::from("Moin! Wie gehts?"));
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("nlrm! drv tvsgh?"));
    }

    #[test]
    fn decrypt_test() {
        let text = decrypt(String::from("nlrm! drv tvsgh?"));
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("moin! wie gehts?"));
    }
}
