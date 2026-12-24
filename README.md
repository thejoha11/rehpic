# rehpic
Utilities for ciphers.

A library to encrypt & decrypt simple ciphers like [A1z26](a1z26), [Atbash](atbash), [Caesar](caesar) or [Vigenere](vigenere).
Each cipher is implemented as a separate module containing functions to encrypt & decrypt plaintext into/out of
the corresponding ciphertext. For Vigenere and Caesar this library additionally provides
//!functions to brute force decyption.

--- 
## Examples
```rs
//Import this crate.
use rust_cipher::*;
//Main function so you can try this example yourself.
fn main() {
//Encrypt plaintext using the Caesar cipher with a shift of 3.
    let ciphertext = caesar::encrypt("Use this library for ciphers!", 3).unwrap();

//Outputs: "Xvh wklv oleudub iru flskhuv!".
    println!("{}", ciphertext);

//Decrypt ciphertext back to plaintext.
    let plaintext = caesar::decrypt(&ciphertext, 3).unwrap();

//Outputs: "Use this library for ciphers!".
    println!("{}", plaintext);
}
```

