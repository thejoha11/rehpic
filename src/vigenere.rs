use crate::*;


pub fn encrypt(mut text: String, key: String) -> Result<String, Box<dyn Error>> {
    let key = get_as_u8(key.to_ascii_lowercase())?;
    if key.iter().any(|x| *x > 26) {
        return Err("Key can only containe Charakters from the alphabet".into());
    }
    let mut count: usize = 0;
    text = get_as_u8(text)?
        .iter_mut()
        .map(|c| if *c <= 26 {
                if count == key.len() {
                    count = 0;
                }
                *c += key[count];
                while *c > 27 {
                    *c -= 26;
                }
                count += 1;
                return ALPHABET[(*c-2) as usize];
            } else {
                return *c as char;
            })
        .into_iter()
        .collect();
    Ok(text)
}

pub fn decrypt(mut text: String, key: String) -> Result<String, Box<dyn Error>> {
    let key = get_as_u8(key.to_ascii_lowercase())?;
    if key.iter().any(|x| *x > 26) {
        return Err("Key can only containe Charakters from the alphabet".into());
    }
    let mut count: usize = 0;
    text = get_as_u8(text)?
        .iter_mut()
        .map(|c| if *c <= 26 {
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
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("toty! wjh mtb jozw."));
    }

    #[test]
    fn decrypt_test() {
        let text = decrypt(String::from("toty! wjh mtb jozw."), String::from("Hallo"));
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("moin! ich bin cool."))
    }
}
