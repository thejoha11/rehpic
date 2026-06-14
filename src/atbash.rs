use crate::*;

//refactor with iter & map
pub fn encrypt_at(mut text: String) -> Result<String, Box<dyn Error>> {
    let new_text = get_as_u8(text)?;
    let mut new_new_text = Vec::new();
    for  mut c in new_text {
        if c <= 26 {
            c = 26 - c;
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
    fn encrypt_at_test() {
        let text = encrypt_at(String::from("Moin! Wie gehts?"));
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("nlrm! drv tvsgh?"));
    }
}
