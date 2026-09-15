//!Utilities for ciphers.
//!
//!A library to encrypt & decrypt simple ciphers like [A1z26](a1z26), [Atbash](atbash), [Caesar](caesar) or [Vigenere](vigenere).
//!Each cipher is implemented as a separate module containing functions to encrypt & decrypt plaintext into/out of
//!the corresponding ciphertext.
//!
//!# Examples
//!```
//!//Import this crate.
//!use rust_cipher::*;
//!
//!//Main function so you can try this example yourself.
//!fn main() {
//!
//!//Encrypt plaintext using the Caesar cipher with a shift of 3.
//!    let ciphertext = caesar::encrypt("use this library for ciphers!", 3).unwrap();
//!
//!//Outputs: "xvh wklv oleudub iru flskhuv!".
//!    println!("{}", ciphertext);
//!
//!//Decrypt ciphertext back to plaintext.
//!    let plaintext = caesar::decrypt(&ciphertext, 3).unwrap();
//!
//!//Outputs: "use this library for ciphers!".
//!    println!("{}", plaintext);
//!}
//!```
//!# Implementation
//!The encrypt/decrypt process for most functions works by converting every letter into
//!its corresponding position in the alphabet or if the character isn't a letter into their [ASCII](https://en.wikipedia.org/wiki/ASCII)
//!value. After said procedure ciphering is performed on the numbers which are then turned back
//!into plain- or ciphertext. For this reason, the passed in text must consist of ASCII characters.
//!
//!When approaching ciphers, one might consider to just use the ASCII values for encryption. However I
//!have decided not to use this implementation and rather opted for a different approach to better preserve
//!the structure of the original plaintext.

#![warn(missing_docs)]

use std::error::Error;

pub mod a1z26;
pub mod atbash;
pub mod caesar;
pub mod vigenere;

///Enum to specify what language is used to brute force decrypt a cipher.
pub enum Language<'a> {
    ///To decrypt english ciphers.
    English,
    ///Provide your on language by giving a path to a list of words.
    Other(&'a str),
}

fn get_as_u8(text: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    if text.is_ascii() == false {
        return Err("String must be ASCII".into());
    }
    let new_text = text
        .to_ascii_lowercase()
        .chars()
        .map(|c| match ALPHABET.binary_search(&c) {
            Ok(num) => num as u8 + 1,
            Err(_) => c as u8,
        })
        .collect::<Vec<u8>>();
    Ok(new_text)
}

fn accuracy(text: String, word_list: &Vec<&str>) -> f64 {
    let mut count = 0.0;
    let text = text.to_ascii_lowercase();
    let words = text
        .split(|c| match ALPHABET.binary_search(&c) {
            Ok(_) => false,
            Err(_) => true,
        })
        .filter(|c| !(*c == ""))
        .collect::<Vec<&str>>();

    for w in &words {
        match word_list.binary_search(&w) {
            Ok(_) => count += 1.0,
            Err(_) => count += 0.0,
        }
    }
    count / words.len() as f64
}

const ALPHABET: [char; 26] = [
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's',
    't', 'u', 'v', 'w', 'x', 'y', 'z',
];

/*
#[derive(PartialEq)]
#[derive(Debug)]
pub enum CipherType {
        Plain,
        Caesar,
        A1Z26,
        Atbash,
        Vigenere
}


#[derive(PartialEq)]
#[derive(Debug)]
pub struct Cipher {
        text: String,
        ciphertype: CipherType
}
impl Cipher {
    pub fn new(t: String, c: CipherType) -> Self {
        Cipher {
            text: t,
            ciphertype: c
        }
    }
}
*/

/*
=====Tests=====
*/
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /*
    #[test]
    fn create_new() {
        let c = Cipher {
                text: String::from("MOIN"),
                ciphertype: CipherType::Plain
        };
        assert_eq!(Cipher::new(String::from("MOIN"),CipherType::Plain),c);
    }
    */

    #[test]
    fn get_as_u8_test() {
        let vec: Vec<u8> = get_as_u8("Moin, ").unwrap();
        assert_eq!(vec, vec!(13, 15, 9, 14, 44, 32));
    }

    #[test]
    fn accuracy_test() {
        let l = fs::read_to_string("assets/english_words.txt").unwrap();

        let mut language = Vec::new();
        for w in l.lines() {
            w.to_string();
            language.push(w);
        }
        let acc = accuracy(String::from("We are cool!"), &language);
        assert_eq!(acc, 1.0);
    }
}
