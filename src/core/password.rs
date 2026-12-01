const UPPERCASE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const DIGITS: &[u8] = b"0123456789";
const SPECIAL: &[u8] = b"!@#$%^&*()-_=+[]{};:,.<>/?";

#[derive(Clone, Copy, Debug)]
pub struct PasswordOptions {
    pub include_uppercase: bool,
    pub include_lowercase: bool,
    pub include_digits: bool,
    pub include_special: bool,
}

impl Default for PasswordOptions {
    fn default() -> Self {
        Self {
            include_uppercase: true,
            include_lowercase: true,
            include_digits: true,
            include_special: false,
        }
    }
}

pub fn generate_passwords(
    options: &PasswordOptions,
    length: usize,
    count: usize,
) -> Result<Vec<String>, String> {
    let alphabet = alphabet(options)?;
    let mut passwords = Vec::with_capacity(count);
    for _ in 0..count {
        passwords.push(generate_password(&alphabet, length)?);
    }
    Ok(passwords)
}

fn generate_password(alphabet: &[u8], length: usize) -> Result<String, String> {
    let mut password = String::with_capacity(length);
    while password.len() < length {
        let index = random_index(alphabet.len())?;
        password.push(alphabet[index] as char);
    }
    Ok(password)
}

fn alphabet(options: &PasswordOptions) -> Result<Vec<u8>, String> {
    let mut alphabet = Vec::new();
    if options.include_uppercase {
        alphabet.extend_from_slice(UPPERCASE);
    }
    if options.include_lowercase {
        alphabet.extend_from_slice(LOWERCASE);
    }
    if options.include_digits {
        alphabet.extend_from_slice(DIGITS);
    }
    if options.include_special {
        alphabet.extend_from_slice(SPECIAL);
    }

    if alphabet.is_empty() {
        Err("Select at least one character set.".to_owned())
    } else {
        Ok(alphabet)
    }
}

fn random_index(alphabet_len: usize) -> Result<usize, String> {
    let acceptance_zone = 256 - (256 % alphabet_len);
    loop {
        let mut byte = [0_u8; 1];
        getrandom::fill(&mut byte).map_err(|error| format!("System random API failed: {error}"))?;
        let value = usize::from(byte[0]);
        if value < acceptance_zone {
            return Ok(value % alphabet_len);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_options_use_letters_and_digits() {
        let alphabet = alphabet(&PasswordOptions::default()).unwrap();

        assert!(alphabet.contains(&b'A'));
        assert!(alphabet.contains(&b'a'));
        assert!(alphabet.contains(&b'0'));
        assert!(!alphabet.contains(&b'!'));
    }

    #[test]
    fn rejects_empty_alphabet() {
        assert!(
            alphabet(&PasswordOptions {
                include_uppercase: false,
                include_lowercase: false,
                include_digits: false,
                include_special: false,
            })
            .is_err()
        );
    }

    #[test]
    fn generates_requested_count_and_length() {
        let passwords = generate_passwords(
            &PasswordOptions {
                include_uppercase: true,
                include_lowercase: false,
                include_digits: false,
                include_special: false,
            },
            12,
            3,
        )
        .unwrap();

        assert_eq!(passwords.len(), 3);
        assert!(passwords.iter().all(|password| password.len() == 12));
        assert!(
            passwords
                .iter()
                .all(|password| password.bytes().all(|byte| UPPERCASE.contains(&byte)))
        );
    }
}
