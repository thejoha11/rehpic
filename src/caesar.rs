use crate::*;

pub fn encrypt_ca(mut text: String, shift: u8) -> Result<String, Box<dyn Error>> {
    if shift > 26 {
        return Err("Shift must be between 1 and 26".into());
    }
    let new_text = get_as_u8(text)?;
    let mut new_new_text = Vec::new();
    for mut c in new_text {
        if c <= 26 {
            c += shift - 1;
            while c > 25 {
                c -= 26;
            }
            new_new_text.push(ALPHABET[c as usize]);
        } else {
            new_new_text.push(c as char);
        }
    }
    text = new_new_text.into_iter().collect();
    Ok(text)
}
/*
=====Tests=====
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_ca_test() {
        let text = encrypt_ca(String::from("Moin, wie gehts"), 20);
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("gich, qcy aybnm"));
    }
}
