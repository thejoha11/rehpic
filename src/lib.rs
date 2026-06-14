use std::error::Error;

mod a1z26;
mod atbash;
mod caesar;
mod vigenere;

fn get_as_u8(mut text: String) -> Result<Vec<u8>,Box<dyn Error>> {
    let mut new_text = Vec::new();
    if text.is_ascii() == false {
        return Err("String must be ASCII".into());
    }
    text = text.to_ascii_lowercase();
    for c in text.chars() {
        new_text.push(match ALPHABET.binary_search(&c) {
                Ok(num) => num as u8 + 1,
                Err(_) => c as u8
        });
    }
    Ok(new_text)
}

const ALPHABET: [char; 26] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z'];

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
        let vec: Vec<u8> = match get_as_u8(String::from("Moin, ")) {
                Ok(v) => v,
                Err(_) => vec!(0)
        };
        assert_eq!(vec, vec!(13, 15, 9, 14, 44, 32));
    }
}
