use crate::*;

pub fn encrypt_a1(mut text: String, seperator: char) -> Result<String, Box<dyn Error>> {
    text = get_as_u8(text)?.iter().map(|n| if *n <= 26 {
        let mut x = n.to_string();
        x.push(seperator);
        x
    } else {
        (*n as char).to_string()
    }).collect::<Vec<_>>().join("");
    Ok(text)
}

pub fn decrypt_a1(mut text: String, seperator: char) -> Result<String, Box<dyn Error>> {
    let mut new_text = text.split(seperator);
    Ok(text)
}
/*
=====Tests=====
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_a1_test() {
        let text = encrypt_a1(String::from("Moin!"), '|');
        match text {
            Ok(_) => println!("Success!"),
            Err(ref e) => println!("Error! {}", e)
        };
        assert_eq!(text.unwrap(), String::from("13|15|9|14|!"));
    }
}
