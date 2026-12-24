//![Vigenere](https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher) is a simple single-key cipher.
//!When encrypting or decrypting text, ciphering using the Caesar cipher is applied to each letter based on the
//!provided key. This module contains functions to encrypt & decrypt Vigenere ciphers.

use crate::*;
use itertools::Itertools;
use std::fs;

///Encrypts plaintext using the Vigenere cipher.
///
///The function takes the plaintext and a String of letters as the key. Each letter of the plaintext is encrypted using
///a Caesar cipher whose shift is determined by the corresponding letter of the key.
///The key is rotated for each letter.
pub fn encrypt(text: &str, key: &str) -> Result<String, Box<dyn Error>> {
    if !text.is_ascii() {
        return Err("text should only contain ASCII charakters".into());
    }
    let key = get_as_u8(&key.to_ascii_lowercase())?;
    if key.iter().any(|x| *x > 26) {
        return Err("key should only contain alphabetic charakters".into());
    }
    let mut count: usize = 0;
    let ciphertext = text
        .chars()
        .map(|c| match c {
            'a'..='z' => {
                if count == key.len() {
                    count = 0;
                }
                let char = (((c as u8 - b'a' + key[count] - 1) % 26) + b'a') as char;
                count += 1;
                char
            }
            'A'..='Z' => {
                if count == key.len() {
                    count = 0;
                }
                let char = (((c as u8 - b'A' + key[count] - 1) % 26) + b'A') as char;
                count += 1;
                char
            }
            _ => c,
        })
        .collect();
    Ok(ciphertext)
}

///Decrypts ciphertext using the Vigenere cipher.
///
///The function takes the ciphertext as well as a key consisting of alphabetic characters. Decrypting works the same as
///encryption, but shifts in the opposite direction.
pub fn decrypt(text: &str, key: &str) -> Result<String, Box<dyn Error>> {
    if !text.is_ascii() {
        return Err("text should only contain ASCII charakters".into());
    }
    let key = get_as_u8(&key.to_ascii_lowercase())?;
    if key.iter().any(|x| *x > 26) {
        return Err("key should only contain alphabetic charakters".into());
    }
    let mut count: usize = 0;
    let ciphertext = text
        .chars()
        .map(|c| match c {
            'a'..='z' => {
                if count == key.len() {
                    count = 0;
                }
                let char = (((c as u8 - b'a' + (27 - key[count])) % 26) + b'a') as char;
                count += 1;
                char
            }
            'A'..='Z' => {
                if count == key.len() {
                    count = 0;
                }
                let char = (((c as u8 - b'A' + (27 - key[count])) % 26) + b'A') as char;
                count += 1;
                char
            }
            _ => c,
        })
        .collect();
    Ok(ciphertext)
}

///Decrypt Vigenere cipher by trying a set number of possibilities.
///
///The function returns the key to decrypt the ciphertext NOT the plaintext. The u8 determines the
///max lenght up to which possible keys will be tryed. When set to 3 for example the last key it
///will try is "zzz".
///
///### Example
///```
///use rehpic::*;
///
///let ciphertext = vigenere::decrypt("brute force", "fun").unwrap();
///
///let shift = vigenere::brute_force_decrypt(ciphertext, 3, Language::English).unwrap();
///```
pub fn brute_force_decrypt(
    text: String,
    lenght: usize,
    lang: Language,
) -> Result<String, Box<dyn Error>> {
    if !text.is_ascii() {
        return Err("text should only contain ASCII charakters".into());
    }
    if lenght == 0 {
        return Err("Key lenght should be at least 1".into());
    }
    let text = text.to_ascii_lowercase();

    let l = fs::read_to_string(match lang {
        Language::English => "assets/english_words.txt",
        Language::Other(p) => p,
    })?;

    let mut language = Vec::new();
    for w in l.lines() {
        w.to_string();
        language.push(w);
    }
    let (combinations, _) = (1..=lenght)
        .flat_map(|n| {
            std::iter::repeat_with(|| ALPHABET.iter().copied())
                .take(n)
                .multi_cartesian_product()
                .map(|chars| {
                    let word = chars.into_iter().collect::<String>();
                    let acc = accuracy(decrypt(&text, &word).unwrap(), &language);
                    (word, acc)
                })
        })
        .reduce(|acc, e| if acc.1 >= e.1 { acc } else { e })
        .unwrap();
    Ok(combinations)
}

/*
=====Tests=====
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_test() {
        let text = encrypt("Moin! ich bin cool.", "Hallo");
        assert_eq!(text.unwrap(), String::from("Toty! wjh mtb jozw."));
    }

    #[test]
    fn decrypt_test() {
        let text = decrypt("Toty! wjh mtb jozw.", "Hallo");
        assert_eq!(text.unwrap(), String::from("Moin! ich bin cool."))
    }

    #[ignore = "takes to long"]
    #[test]
    fn brute_force_decrypt_test() {
        let key = brute_force_decrypt(
            String::from("dlc aygmo zbsux jmh nswtq yzcb pyjc bykq."),
            3,
            Language::English,
        );
        assert_eq!(key.unwrap(), String::from("key"));

        let key2 = brute_force_decrypt(
            String::from(
                "bobgqfvf ocur ub bja tweyg: zrribnnzm nzr qedsnhfojyq. digfszae hpnf kqyx aigov nbd ovl bcafuptr hothq difesl nds qedsnhfojyq. ov rjoucxs ebgzl oq l qa fvm ffobrysvg",
            ),
            4,
            Language::English,
        );

        assert_eq!(key2.unwrap(), String::from("moin"))
    }
}
