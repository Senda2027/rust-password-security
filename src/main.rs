use std::io::{self, Write};
use rust_password_security::analyze;

fn main() -> io::Result<()> {
    println!("Password Security Analyzer | Queiroz Digital Solutions");
    println!("Use apenas senhas ficticias: a entrada fica visivel no terminal.");
    print!("Digite uma senha de teste: ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let password = input.trim_end_matches(['\r', '\n']);
    let result = analyze(password);
    println!("Comprimento: {} caracteres", result.length);
    println!("Classificacao: {}", result.level);
    for suggestion in result.suggestions { println!("- {suggestion}"); }
    println!("Aviso: esta avaliacao nao verifica vazamentos nem garante seguranca.");
    Ok(())
}
