mod lista_simples;
mod lista_circular_dupla;
mod pilha;

use lista_simples::ListaSimples;
use lista_circular_dupla::ListaCircularDupla;
use pilha::{Pilha, AnalisadorSintatico};
use std::io::{self, Write};

fn main() {
    loop {
        println!("\n========== DESAFIO DE ESTRUTURAS DE DADOS EM RUST ==========");
        println!("1. Lista Simples");
        println!("2. Lista Circular Duplamente Encadeada");
        println!("3. Pilha - Analisador Sintático");
        println!("0. Sair");
        print!("Escolha uma opção: ");
        io::stdout().flush().unwrap();

        let mut escolha = String::new();
        io::stdin().read_line(&mut escolha).unwrap();

        match escolha.trim() {
            "1" => menu_lista_simples(),
            "2" => menu_lista_circular_dupla(),
            "3" => menu_pilha(),
            "0" => {
                println!("Encerrando programa...");
                break;
            }
            _ => println!("Opção inválida!"),
        }
    }
}

fn menu_lista_simples() {
    let mut lista: ListaSimples<i32> = ListaSimples::new();

    loop {
        println!("\n--- LISTA SIMPLES ---");
        println!("1. Inserir elemento");
        println!("2. Inserir em posição específica");
        println!("3. Ler elemento");
        println!("4. Atualizar elemento");
        println!("5. Remover elemento (por índice)");
        println!("6. Listar elementos");
        println!("7. Limpar lista");
        println!("0. Voltar");
        print!("Escolha uma opção: ");
        io::stdout().flush().unwrap();

        let mut opcao = String::new();
        io::stdin().read_line(&mut opcao).unwrap();

        match opcao.trim() {
            "1" => {
                print!("Digite o valor: ");
                io::stdout().flush().unwrap();
                let mut valor = String::new();
                io::stdin().read_line(&mut valor).unwrap();
                if let Ok(n) = valor.trim().parse::<i32>() {
                    lista.insert(n);
                    println!("✓ Elemento inserido com sucesso!");
                } else {
                    println!("✗ Valor inválido!");
                }
            }
            "2" => {
                print!("Digite a posição (índice): ");
                io::stdout().flush().unwrap();
                let mut pos = String::new();
                io::stdin().read_line(&mut pos).unwrap();

                print!("Digite o valor: ");
                io::stdout().flush().unwrap();
                let mut valor = String::new();
                io::stdin().read_line(&mut valor).unwrap();

                if let (Ok(index), Ok(n)) = (pos.trim().parse::<usize>(), valor.trim().parse::<i32>()) {
                    match lista.insert_at(index, n) {
                        Ok(_) => println!("✓ Elemento inserido com sucesso!"),
                        Err(e) => println!("✗ Erro: {}", e),
                    }
                } else {
                    println!("✗ Valor inválido!");
                }
            }
            "3" => {
                print!("Digite o índice: ");
                io::stdout().flush().unwrap();
                let mut idx = String::new();
                io::stdin().read_line(&mut idx).unwrap();

                if let Ok(index) = idx.trim().parse::<usize>() {
                    match lista.get(index) {
                        Some(valor) => println!("✓ Elemento encontrado: {}", valor),
                        None => println!("✗ Índice não encontrado!"),
                    }
                } else {
                    println!("✗ Índice inválido!");
                }
            }
            "4" => {
                print!("Digite o índice: ");
                io::stdout().flush().unwrap();
                let mut idx = String::new();
                io::stdin().read_line(&mut idx).unwrap();

                print!("Digite o novo valor: ");
                io::stdout().flush().unwrap();
                let mut valor = String::new();
                io::stdin().read_line(&mut valor).unwrap();

                if let (Ok(index), Ok(n)) = (idx.trim().parse::<usize>(), valor.trim().parse::<i32>()) {
                    match lista.update(index, n) {
                        Ok(_) => println!("✓ Elemento atualizado com sucesso!"),
                        Err(e) => println!("✗ Erro: {}", e),
                    }
                } else {
                    println!("✗ Valor inválido!");
                }
            }
            "5" => {
                print!("Digite o índice para remover: ");
                io::stdout().flush().unwrap();
                let mut idx = String::new();
                io::stdin().read_line(&mut idx).unwrap();

                if let Ok(index) = idx.trim().parse::<usize>() {
                    match lista.remove(index) {
                        Ok(valor) => println!("✓ Elemento removido: {}", valor),
                        Err(e) => println!("✗ Erro: {}", e),
                    }
                } else {
                    println!("✗ Índice inválido!");
                }
            }
            "6" => {
                println!("Tamanho da lista: {}", lista.len());
                lista.display();
            }
            "7" => {
                lista.clear();
                println!("✓ Lista limpa!");
            }
            "0" => break,
            _ => println!("✗ Opção inválida!"),
        }
    }
}

fn menu_lista_circular_dupla() {
    let mut lista: ListaCircularDupla<i32> = ListaCircularDupla::new();

    loop {
        println!("\n--- LISTA CIRCULAR DUPLAMENTE ENCADEADA ---");
        println!("1. Inserir elemento");
        println!("2. Inserir em posição específica");
        println!("3. Ler elemento");
        println!("4. Atualizar elemento");
        println!("5. Remover elemento (por índice)");
        println!("6. Listar elementos");
        println!("7. Limpar lista");
        println!("0. Voltar");
        print!("Escolha uma opção: ");
        io::stdout().flush().unwrap();

        let mut opcao = String::new();
        io::stdin().read_line(&mut opcao).unwrap();

        match opcao.trim() {
            "1" => {
                print!("Digite o valor: ");
                io::stdout().flush().unwrap();
                let mut valor = String::new();
                io::stdin().read_line(&mut valor).unwrap();
                if let Ok(n) = valor.trim().parse::<i32>() {
                    lista.insert(n);
                    println!("✓ Elemento inserido com sucesso!");
                } else {
                    println!("✗ Valor inválido!");
                }
            }
            "2" => {
                print!("Digite a posição (índice): ");
                io::stdout().flush().unwrap();
                let mut pos = String::new();
                io::stdin().read_line(&mut pos).unwrap();

                print!("Digite o valor: ");
                io::stdout().flush().unwrap();
                let mut valor = String::new();
                io::stdin().read_line(&mut valor).unwrap();

                if let (Ok(index), Ok(n)) = (pos.trim().parse::<usize>(), valor.trim().parse::<i32>()) {
                    match lista.insert_at(index, n) {
                        Ok(_) => println!("✓ Elemento inserido com sucesso!"),
                        Err(e) => println!("✗ Erro: {}", e),
                    }
                } else {
                    println!("✗ Valor inválido!");
                }
            }
            "3" => {
                print!("Digite o índice: ");
                io::stdout().flush().unwrap();
                let mut idx = String::new();
                io::stdin().read_line(&mut idx).unwrap();

                if let Ok(index) = idx.trim().parse::<usize>() {
                    match lista.get(index) {
                        Some(valor) => println!("✓ Elemento encontrado: {}", valor),
                        None => println!("✗ Índice não encontrado!"),
                    }
                } else {
                    println!("✗ Índice inválido!");
                }
            }
            "4" => {
                print!("Digite o índice: ");
                io::stdout().flush().unwrap();
                let mut idx = String::new();
                io::stdin().read_line(&mut idx).unwrap();

                print!("Digite o novo valor: ");
                io::stdout().flush().unwrap();
                let mut valor = String::new();
                io::stdin().read_line(&mut valor).unwrap();

                if let (Ok(index), Ok(n)) = (idx.trim().parse::<usize>(), valor.trim().parse::<i32>()) {
                    match lista.update(index, n) {
                        Ok(_) => println!("✓ Elemento atualizado com sucesso!"),
                        Err(e) => println!("✗ Erro: {}", e),
                    }
                } else {
                    println!("✗ Valor inválido!");
                }
            }
            "5" => {
                print!("Digite o índice para remover: ");
                io::stdout().flush().unwrap();
                let mut idx = String::new();
                io::stdin().read_line(&mut idx).unwrap();

                if let Ok(index) = idx.trim().parse::<usize>() {
                    match lista.remove(index) {
                        Ok(valor) => println!("✓ Elemento removido: {}", valor),
                        Err(e) => println!("✗ Erro: {}", e),
                    }
                } else {
                    println!("✗ Índice inválido!");
                }
            }
            "6" => {
                println!("Tamanho da lista: {}", lista.len());
                lista.display();
            }
            "7" => {
                lista.clear();
                println!("✓ Lista limpa!");
            }
            "0" => break,
            _ => println!("✗ Opção inválida!"),
        }
    }
}

fn menu_pilha() {
    loop {
        println!("\n--- PILHA - ANALISADOR SINTÁTICO ---");
        println!("1. Testar com texto manual");
        println!("2. Testar com arquivo");
        println!("3. Demonstração de Pilha");
        println!("0. Voltar");
        print!("Escolha uma opção: ");
        io::stdout().flush().unwrap();

        let mut opcao = String::new();
        io::stdin().read_line(&mut opcao).unwrap();

        match opcao.trim() {
            "1" => {
                print!("Digite o texto a validar: ");
                io::stdout().flush().unwrap();
                let mut texto = String::new();
                io::stdin().read_line(&mut texto).unwrap();

                let mut analisador = AnalisadorSintatico::new();
                match analisador.validar(texto.trim()) {
                    Ok(_) => println!("✓ Delimitadores balanceados corretamente!"),
                    Err(e) => println!("✗ Erro: {}", e),
                }
            }
            "2" => {
                print!("Digite o caminho do arquivo: ");
                io::stdout().flush().unwrap();
                let mut caminho = String::new();
                io::stdin().read_line(&mut caminho).unwrap();

                let mut analisador = AnalisadorSintatico::new();
                match analisador.validar_arquivo(caminho.trim()) {
                    Ok(_) => println!("✓ Delimitadores do arquivo balanceados corretamente!"),
                    Err(e) => println!("✗ Erro: {}", e),
                }
            }
            "3" => {
                let mut pilha: Pilha<char> = Pilha::new();
                println!("\n--- DEMONSTRAÇÃO DE PILHA ---");
                
                let chars = vec!['A', 'B', 'C', 'D', 'E'];
                for c in &chars {
                    pilha.push(*c);
                    println!("Push {}: {}", c, pilha);
                }

                println!("\nRemovendo elementos:");
                while !pilha.is_empty() {
                    if let Some(item) = pilha.pop() {
                        println!("Pop {}: {}", item, pilha);
                    }
                }
            }
            "0" => break,
            _ => println!("✗ Opção inválida!"),
        }
    }
}
