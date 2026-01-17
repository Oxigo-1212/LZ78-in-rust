use std::collections::HashMap;

pub fn lz78_encode(encode: &str) -> Vec<(usize, char)> {
    let mut dictionary: HashMap<String, usize> = HashMap::new();
    let mut encoded: Vec<(usize, char)> = Vec::new();
    let mut last_seen_index: usize = 0;
    let mut current_prefix = String::new();
    for c in encode.chars() {
        let mut potential_prefix = current_prefix.clone();
        potential_prefix.push(c);
        if let Some(&index) = dictionary.get(&potential_prefix) {
            current_prefix = potential_prefix;
            last_seen_index = index;
        } else {
            if !current_prefix.is_empty() {
                encoded.push((last_seen_index, c));
            } else {
                encoded.push((0, c));
            }
            dictionary.insert(potential_prefix.clone(), dictionary.len() + 1);
            current_prefix.clear();
            last_seen_index = 0;
        }
    }

    if !current_prefix.is_empty() {
        encoded.push((last_seen_index, '\0'));
    }
    encoded
}

pub fn lz78_decode(decode: &[(usize, char)]) -> String {
    let mut dictionary: HashMap<usize, String> = HashMap::new();
    let mut decoded: String = String::new();
    for (index, c) in decode.iter() {
        if *index == 0 {
            decoded.push(*c);
            let dict_index = dictionary.len() + 1;
            dictionary.insert(dict_index, c.to_string());
        } else {
            let prefix = dictionary.get(index).unwrap();
            let new_string = format!("{}{}", prefix, c);
            decoded.push_str(&new_string);
            let dict_index = dictionary.len() + 1;
            dictionary.insert(dict_index, new_string);
        }
    }
    decoded
}
