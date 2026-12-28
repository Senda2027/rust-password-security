pub struct Analysis {
    pub level: &'static str,
    pub suggestions: Vec<&'static str>,
    pub length: usize,
}

pub fn analyze(password: &str) -> Analysis {
    let length = password.chars().count();
    let lower = password.chars().any(|c| c.is_lowercase());
    let upper = password.chars().any(|c| c.is_uppercase());
    let digit = password.chars().any(|c| c.is_numeric());
    let symbol = password.chars().any(|c| !c.is_alphanumeric() && !c.is_whitespace());
    let normalized = password.to_lowercase();
    let common = ["123456", "password", "senha", "qwerty", "admin", "123456789"];
    let predictable = common.iter().any(|p| normalized.contains(p));
    let mut suggestions = Vec::new();
    if length < 15 { suggestions.push("Prefira uma frase-senha longa, com pelo menos 15 caracteres."); }
    if predictable { suggestions.push("Evite palavras e sequencias muito conhecidas."); }
    if !lower || !upper || !digit || !symbol {
        suggestions.push("Misturar tipos de caracteres pode ajudar, mas comprimento e imprevisibilidade importam mais.");
    }
    if length == 0 { suggestions.push("Digite uma senha de exemplo para avaliar."); }
    let variety = [lower, upper, digit, symbol].iter().filter(|&&x| x).count();
    let level = if predictable || length < 8 { "Fraca" }
        else if length >= 15 && variety >= 2 { "Forte (estimativa educativa)" }
        else { "Moderada" };
    Analysis { level, suggestions, length }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn empty_is_weak() { assert_eq!(analyze("").level, "Fraca"); }
    #[test] fn common_is_weak() { assert_eq!(analyze("Password123456!").level, "Fraca"); }
    #[test] fn long_passphrase() { assert_eq!(analyze("Cacto azul sobre montanhas 42").level, "Forte (estimativa educativa)"); }
    #[test] fn short_is_weak() { assert_eq!(analyze("abc123").level, "Fraca"); }
}
