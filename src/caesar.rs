//![Caesar cipher](https://en.wikipedia.org/wiki/Caesar_cipher) is probably the most-well known
//!cipher. When encrypting plaintext with the Caesar cipher every letter is shifted by a certain
//!number. This module contains functions to encrypt & decrypt Caesar ciphers.

use std::fs;

use crate::*;

///Encrypt plaintext to Caesar cipher.
///
///The function takes the plaintext as well as a shift value between 1 and 26 as arguments. Plaintext is
///ciphered by shifting every letter forward by the specified amount in the alphabet.
pub fn encrypt(mut text: String, shift: u8) -> Result<String, Box<dyn Error>> {
    if shift > 26 {
        return Err("Shift must be between 1 and 26".into());
    }
    if shift == 0 {
        return Ok(text);
    }
    text = get_as_u8(text)?
        .iter_mut()
        .map(|c| {
            if *c <= 26 {
                *c += shift - 1;
                if *c > 25 {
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

///Decrypt Caesar cipher by trying every possibility.
pub fn brute_force_decrypt(text: String, lang: Language) -> Result<u8, Box<dyn Error>> {
    if !text.is_ascii() {
        return Err("String must be ASCII".into());
    }

    let l = fs::read_to_string(match lang {
        Language::English => "assets/english_words.txt",
        Language::Other(p) => p,
    })?;

    let mut language = Vec::new();
    for w in l.lines() {
        w.to_string();
        language.push(w);
    }

    let (shift, _) = (1..=26)
        .into_iter()
        .map(|s| {
            let acc = accuracy(decrypt(text.clone(), s).unwrap(), &language);
            (s, acc)
        })
        .reduce(|acc, e| if acc.1 >= e.1 { acc } else { e })
        .unwrap_or((0, 0.0));

    Ok(shift)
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

    #[test]
    fn brute_force_decrypt_test() {
        let shift = brute_force_decrypt(
            String::from(
                "Ur ftq hmxgq ue ragzp ftqz Dqegxf::Aw ue dqfgdzqp, oazfmuzuzs ftq uzpqj ar ftq ymfotuzs qxqyqzf. Ur ftqdq mdq ygxfubxq ymfotqe, ftqz mzk azq ar ftq ymfotqe oagxp nq dqfgdzqp. Ftq uzpqj ue otaeqz pqfqdyuzuefuomxxk, ngf ue egnvqof fa otmzsq uz rgfgdq hqdeuaze ar Dgef. Ur ftq hmxgq ue zaf ragzp ftqz Dqegxf::Qdd ue dqfgdzqp, oazfmuzuzs ftq uzpqj itqdq m ymfotuzs qxqyqzf oagxp nq uzeqdfqp ituxq ymuzfmuzuzs eadfqp adpqd.",
            ),
            Language::English,
        );
        assert_eq!(shift.unwrap(), 12);
    }
}
