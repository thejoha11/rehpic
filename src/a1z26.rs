//!A1Z26 is a simple [substitution cipher](https://en.wikipedia.org/wiki/Substitution_cipher) which
//!replaces every letter with its corresponding position in the alphabet. This module contains
//!functions to encrypt & decrypt A1Z26 ciphers.

use crate::*;

///Encrypt plaintext using the A1Z26 cipher.
///
///This replaces every letter with its corresponding position in the alphabet. Additionally a
///separator between each number is defined.
pub fn encrypt(mut text: String, separator: char) -> Result<String, Box<dyn Error>> {
    text = get_as_u8(text)?
        .iter()
        .map(|n| {
            if *n <= 26 {
                let mut x = n.to_string();
                x.push(separator);
                x
            } else {
                (*n as char).to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("");
    Ok(text)
}

///Decrypt A1Z26 ciphers into plaintext.
///
///Replaces every number separated by a specified character with its corresponding letter.
///Numbers greater than 26 will not be turned into letters.
pub fn decrypt(mut text: String, separator: char) -> Result<String, Box<dyn Error>> {
    text = text
        .split(separator)
        .map(|c| match c.parse::<u8>() {
            Ok(num) => {
                if num <= 26 {
                    ALPHABET[(num - 1) as usize].to_string()
                } else {
                    num.to_string()
                }
            }
            Err(_) => (*c).to_string(),
        })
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
        let text = encrypt(String::from("Moin! "), '|');
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("13|15|9|14|! "));
    }

    #[test]
    fn decrypt_test() {
        let text = decrypt(String::from("13|15|9|14|32|! "), '|');
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e),
        };
        assert_eq!(text.unwrap(), String::from("moin32! "));
    }
}
