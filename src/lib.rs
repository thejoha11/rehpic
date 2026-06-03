use std::error::Error;

#[derive(PartialEq)]
#[derive(Debug)]
pub enum CipherType {
        Plain,
        Caesar,
        A1Z26,
        Atbash,
        Vigenere
}

const ALPHABET: [char; 26] = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z'];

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

    fn get_as_u8(&mut self) -> Result<Vec<u8>,Box<dyn Error>> {
        let mut new_text = Vec::new();
        if self.text.is_ascii() {
            self.text = self.text.to_ascii_lowercase();
            for c in self.text.chars() {
                new_text.push(match ALPHABET.binary_search(&c) {
                        Ok(num) => num as u8 + 1,
                        Err(_) => 0
                });
            }
            Ok(new_text)
        } else {
            Err("String must be ASCII".into())
        }
    }

    pub fn encrypt_a1(&mut self) -> Result<(), Box<dyn Error>> {
        if self.ciphertype == CipherType::Plain {
            self.text = self.get_as_u8()?.iter().map(|n| n.to_string()).collect::<String>();
            self.ciphertype = CipherType::A1Z26;
            Ok(())
        } else {
            Err("Can only encrypt plaintext".into())
        }
    }

    pub fn encrypt_ca(&mut self, shift: u8) -> Result<(), Box<dyn Error>> {
        if self.ciphertype == CipherType::Plain {
            if shift <= 26 {
                let new_text = self.get_as_u8()?;
                let mut new_new_text = Vec::new();
                for  mut c in new_text {
                    if c != 0 {
                        c += shift - 1;
                        while c > 25 {
                            c -= 26;
                        }
                        new_new_text.push(ALPHABET[c as usize]);
                    } else {
                        new_new_text.push(' ');
                    }
                }
                self.text = new_new_text.into_iter().collect();
                self.ciphertype = CipherType::Caesar;
                Ok(())
            } else {
                Err("Shift must be between 1 and 26".into())
            }
        } else {
            Err("Can only encrypt plaintext".into())
        }
    }

    pub fn encrypt_at(&mut self) -> Result<(), Box<dyn Error>> {
        if self.ciphertype == CipherType::Plain {
            let new_text = self.get_as_u8()?;
            let mut new_new_text = Vec::new();
            for  mut c in new_text {
                if c != 0 {
                    c = 26 - c;
                    new_new_text.push(ALPHABET[c as usize]);
                } else {
                    new_new_text.push(' ');
                }
            }
            self.text = new_new_text.into_iter().collect();
            self.ciphertype = CipherType::Atbash;
            Ok(())
        } else {
            Err("Can only encrypt plaintext".into())
        }
    }
}

/*
=====Tests=====
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_new() {
        let c = Cipher {
                text: String::from("MOIN"),
                ciphertype: CipherType::Plain
        };
        assert_eq!(Cipher::new(String::from("MOIN"),CipherType::Plain),c);
    }

    #[test]
    fn get_as_u8_test() {
        let mut c = Cipher::new(String::from("Moin, "), CipherType::Plain);
        let vec: Vec<u8> = match c.get_as_u8() {
                Ok(v) => v,
                Err(_) => vec!(0)
        };
        assert_eq!(vec, vec!(13, 15, 9, 14, 0, 0));
    }

    #[test]
    fn encrypt_a1_test() {
        let mut c = Cipher::new(String::from("Moin "), CipherType::Plain);
        match c.encrypt_a1() {
            Ok(_) => println!("Success!"),
            Err(e) => println!("Error! {}", e)
        };
        assert_eq!(c.text, String::from("13159140"));
    }

    #[test]
    fn encrypt_ca_test() {
        let mut c = Cipher::new(String::from("Moin, wie gehts"), CipherType::Plain);
        match c.encrypt_ca(20) {
            Ok(_) => println!("Success!"),
            Err(e) => println!("Error! {}", e)
        };
        assert_eq!(c.text, String::from("gich  qcy aybnm"));
    }

    #[test]
    fn encrypt_at_test() {
        let mut c = Cipher::new(String::from("Moin"), CipherType::Plain);
        match c.encrypt_at() {
            Ok(_) => println!("Success!"),
            Err(e) => println!("Error! {}", e)
        };
        assert_eq!(c.text, String::from("nlrm"));
    }
}
