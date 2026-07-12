# rust_cipher
Utilities for ciphers.

A library to encrypt & decrypt simple ciphers like [A1z26](a1z26), [Atbash](atbash), [Caesar](caesar) or [Vigenere](vigenere).
Each cipher is implemented as a separate module containing functions to encrypt & decrypt plaintext into/out of
the corresponding ciphertext.

--- 
## Examples
```
//Import this crate.
use rust_cipher::*;
//Main function so you can try this example yourself.
fn main() {
//Encrypt plaintext using the Caesar cipher with a shift of 3.
    let ciphertext = caesar::encrypt(String::from("use this library for ciphers!"), 3).unwrap();

//Outputs: "xvh wklv oleudub iru flskhuv!".
    println!("{}", ciphertext);

//Decrypt ciphertext back to plaintext.
    let plaintext = caesar::decrypt(ciphertext, 3).unwrap();

//Outputs: "use this library for ciphers!".
    println!("{}", plaintext);
}
```
---
## Implementation
The encrypt/decrypt process for most functions works by converting every letter into
its corresponding position in the alphabet or if the character isn't a letter into their [ASCII](https://en.wikipedia.org/wiki/ASCII)
value. After said procedure ciphering is performed on the numbers which are then turned back
into plain- or ciphertext. For this reason, the passed in text must consist of ASCII characters.

When approaching ciphers, one might consider to just use the ASCII values for encryption. However I
have decided not to use this implementation and rather opted for a different approach to better preserve
the structure of the original plaintext.

