//![Vigenere](https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher) is a simple single-key cipher.
//!When encrypting or decrypting text, ciphering using the Caesar cipher is applied to each letter based on the
//!provided key. This module contains functions to encrypt & decrypt Vigenere ciphers.

use crate::*;

///Encrypts plaintext using the Vigenere cipher.
///
///The function takes the plaintext and a String of letters as the key. Each letter of the plaintext is encrypted using
///a Caesar cipher whose shift is determined by the corresponding letter of the key.
///The key is rotated for each letter.
pub fn encrypt(mut text: String, key: String) -> Result<String, Box<dyn Error>> {
    let key = get_as_u8(key.to_ascii_lowercase())?;
    if key.iter().any(|x| *x > 26) {
        return Err("Key can only contain alphabetic charakters".into());
    }
    let mut count: usize = 0;
    text = get_as_u8(text)?
        .iter_mut()
        .map(|c| {
            if *c <= 26 {
                if count == key.len() {
                    count = 0;
                }
                *c += key[count];
                while *c > 27 {
                    *c -= 26;
                }
                count += 1;
                return ALPHABET[(*c - 2) as usize];
            } else {
                return *c as char;
            }
        })
        .into_iter()
        .collect();
    Ok(text)
}

///Decrypts ciphertext using the Vigenere cipher.
///
///The function takes the ciphertext as well as a key consisting of alphabetic characters. Decrypting works the same as
///encryption, but shifts in the opposite direction.
pub fn decrypt(mut text: String, key: String) -> Result<String, Box<dyn Error>> {
    let key = get_as_u8(key.to_ascii_lowercase())?;
    if key.iter().any(|x| *x > 26) {
        return Err("Key can only contain alphabetic charakters".into());
    }
    let mut count: usize = 0;
    text = get_as_u8(text)?
        .iter_mut()
        .map(|c| {
            if *c <= 26 {
                if count == key.len() {
                    count = 0;
                }
                *c += 26 - key[count];
                while *c > 26 {
                    *c -= 26;
                }
                count += 1;
                return ALPHABET[(*c) as usize];
            } else {
                return *c as char;
            }
        })
        .into_iter()
        .collect();
    Ok(text)
}

/*
=====Tests=====
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_test() {
        let text = encrypt(String::from("Moin! ich bin cool."), String::from("Hallo"));
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("toty! wjh mtb jozw."));
    }

    #[test]
    fn decrypt_test() {
        let text = decrypt(String::from("toty! wjh mtb jozw."), String::from("Hallo"));
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("moin! ich bin cool."))
    }
}
