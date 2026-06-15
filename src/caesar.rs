use crate::*;

pub fn encrypt(mut text: String, shift: u8) -> Result<String, Box<dyn Error>> {
    if shift > 26 {
        return Err("Shift must be between 1 and 26".into());
    }
    text = get_as_u8(text)?
        .iter_mut()
        .map(|c| if *c <= 26 {
            *c += shift - 1;
            while *c > 25 {
                *c -= 26;
            }
            return ALPHABET[*c as usize];
        } else {
            return *c as char;
        })
        .collect();
    Ok(text)
}

pub fn decrypt(text: String, shift: u8) -> Result<String, Box<dyn Error>> {
    encrypt(text, 26 - shift)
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
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("gich, qcy aybnm"));
    }

    #[test]
    fn decrypt_test() {
        let text = decrypt(String::from("gich, qcy aybnm"), 20);
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("moin, wie gehts"));
    }
}
