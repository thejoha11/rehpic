use crate::*;

pub fn encrypt_vi(mut text: String, key: String) -> Result<String, Box<dyn Error>> {
    let mut new_key = Vec::new();
    let key = key.to_ascii_lowercase();
    for c in key.chars() {
        new_key.push(match ALPHABET.binary_search(&c) {
                Ok(num) => num as u8 + 1,
                Err(_) => c as u8
        });
    }
    if new_key.iter().any(|x| *x > 26) {
        return Err("Key can only containe Charakters from the alphabet".into());
    }
    let new_text = get_as_u8(text)?;
    let mut new_new_text = Vec::new();
    let mut count: usize = 0;
    for mut c in new_text {
        if c <= 26 {
            if count == new_key.len() {
                count = 0;
            }
            c += new_key[count];
            while c > 27 {
                c -= 26;
            }
            new_new_text.push(ALPHABET[(c-2) as usize]);
            count += 1;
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
    fn encrypt_vi_test() {
        let text = encrypt_vi(String::from("Moin! ich bin cool."), String::from("Hallo"));
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("toty! wjh mtb jozw."));
    }
}
