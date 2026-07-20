//![Caesar cipher](https://en.wikipedia.org/wiki/Caesar_cipher) is probably the most-well known
//!cipher. When encrypting plaintext with the Caesar cipher every letter is shifted by a certain
//!number. This module contains functions to encrypt & decrypt Caesar ciphers.

use crate::*;

///Encrypt plaintext to Caesar cipher.
///
///The function takes the plaintext as well as a shift value between 1 and 26 as arguments. Plaintext is
///ciphered by shifting every letter forward by the specified amount in the alphabet.
pub fn encrypt(mut text: String, shift: u8) -> Result<String, Box<dyn Error>> {
    if shift > 26 {
        return Err("Shift must be between 1 and 26".into());
    }
    text = get_as_u8(text)?
        .iter_mut()
        .map(|c| {
            if *c <= 26 {
                *c += shift - 1;
                while *c > 25 {
                    *c -= 26;
                }
                return ALPHABET[*c as usize];
            } else {
                return *c as char;
            }
        })
        .collect();
    Ok(text)
}

///Decrypt Caesar cipher into plaintext.
///
///The function takes the ciphertext as well as a number between 1 and 26 as arguments. It behaves
///similarly to encrypting, but shifts letters backwards.
pub fn decrypt(text: String, shift: u8) -> Result<String, Box<dyn Error>> {
    encrypt(text, 26 - shift)
}

pub fn brute_force_decrypt(text: String) -> Result<String, Box<dyn Error>> {
    unimplemented!();
}

/*
=====Tests=====
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_test() {
        let text = encrypt(String::from("Moin, wie gehts"), 20);
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("gich, qcy aybnm"));
    }

    #[test]
    fn decrypt_test() {
        let text = decrypt(String::from("gich, qcy aybnm"), 20);
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("moin, wie gehts"));
    }
}
