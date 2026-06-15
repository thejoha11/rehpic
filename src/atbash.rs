use crate::*;

pub fn encrypt(mut text: String) -> Result<String, Box<dyn Error>> {
    text = get_as_u8(text)?
        .iter_mut()
        .map(|c| if *c <= 26 {
                *c = 26 - *c;
                return ALPHABET[*c as usize];
            } else {
                return *c as char;
            })
        .into_iter()
        .collect();
    Ok(text)
}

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
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("nlrm! drv tvsgh?"));
    }

    #[test]
    fn decrypt_test() {
        let text = decrypt(String::from("nlrm! drv tvsgh?"));
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("moin! wie gehts?"));
    }
}
