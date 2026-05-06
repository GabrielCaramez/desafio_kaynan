/// Implementação de Pilha (Stack) com Analisador Sintático
/// Valida o balanceamento de parênteses, colchetes e chaves

use std::fmt;

#[derive(Clone, Debug)]
pub struct Pilha<T> {
    items: Vec<T>,
}

impl<T: Clone> Pilha<T> {
    /// Cria uma nova pilha vazia
    pub fn new() -> Self {
        Pilha {
            items: Vec::new(),
        }
    }

    /// Insere um elemento no topo da pilha (PUSH)
    pub fn push(&mut self, item: T) {
        self.items.push(item);
    }

    /// Remove e retorna o elemento do topo da pilha (POP)
    pub fn pop(&mut self) -> Option<T> {
        self.items.pop()
    }

    /// Retorna uma referência ao elemento do topo sem remover (PEEK)
    pub fn peek(&self) -> Option<&T> {
        self.items.last()
    }

    /// Verifica se a pilha está vazia
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Retorna o tamanho da pilha
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Limpa toda a pilha
    pub fn clear(&mut self) {
        self.items.clear();
    }
}

impl<T: Clone + fmt::Display> fmt::Display for Pilha<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[")?;
        for (i, item) in self.items.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}", item)?;
        }
        write!(f, "]")
    }
}

impl<T: Clone + Default> Default for Pilha<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// Analisador Sintático para validar balanceamento de parênteses, colchetes e chaves
pub struct AnalisadorSintatico {
    delimitadores_abertos: Vec<char>,
}

impl AnalisadorSintatico {
    /// Cria um novo analisador
    pub fn new() -> Self {
        AnalisadorSintatico {
            delimitadores_abertos: Vec::new(),
        }
    }

    /// Verifica se um caractere é um delimitador de abertura
    fn is_abertura(&self, c: char) -> bool {
        matches!(c, '(' | '[' | '{')
    }

    /// Verifica se um caractere é um delimitador de fechamento
    fn is_fechamento(&self, c: char) -> bool {
        matches!(c, ')' | ']' | '}')
    }

    /// Retorna o delimitador correspondente
    fn get_correspondente(&self, c: char) -> char {
        match c {
            '(' => ')',
            '[' => ']',
            '{' => '}',
            ')' => '(',
            ']' => '[',
            '}' => '{',
            _ => ' ',
        }
    }

    /// Valida o balanceamento de delimitadores em uma string
    pub fn validar(&mut self, texto: &str) -> Result<bool, String> {
        self.delimitadores_abertos.clear();

        for c in texto.chars() {
            if self.is_abertura(c) {
                self.delimitadores_abertos.push(c);
            } else if self.is_fechamento(c) {
                if self.delimitadores_abertos.is_empty() {
                    return Err(format!(
                        "Fechamento sem abertura: '{}' em posição após '{}'",
                        c,
                        if self.delimitadores_abertos.is_empty() {
                            "nada".to_string()
                        } else {
                            self.delimitadores_abertos[self.delimitadores_abertos.len() - 1]
                                .to_string()
                        }
                    ));
                }

                let ultimo = self.delimitadores_abertos.pop().unwrap();
                let correspondente = self.get_correspondente(ultimo);

                if c != correspondente {
                    return Err(format!(
                        "Fechamento incorreto: esperado '{}', obtido '{}'",
                        correspondente, c
                    ));
                }
            }
        }

        if !self.delimitadores_abertos.is_empty() {
            return Err(format!(
                "Delimitadores não fechados: {:?}",
                self.delimitadores_abertos
            ));
        }

        Ok(true)
    }

    /// Valida um arquivo verificando o balanceamento
    pub fn validar_arquivo(&mut self, caminho: &str) -> Result<bool, String> {
        use std::fs;

        let conteudo = fs::read_to_string(caminho)
            .map_err(|e| format!("Erro ao ler arquivo: {}", e))?;

        self.validar(&conteudo)
    }
}

impl Default for AnalisadorSintatico {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pilha_operacoes() {
        let mut pilha = Pilha::new();
        pilha.push(1);
        pilha.push(2);
        pilha.push(3);

        assert_eq!(pilha.len(), 3);
        assert_eq!(pilha.pop(), Some(3));
        assert_eq!(pilha.pop(), Some(2));
        assert_eq!(pilha.len(), 1);
    }

    #[test]
    fn test_balanceamento_correto() {
        let mut analisador = AnalisadorSintatico::new();
        assert_eq!(analisador.validar("()[]{}"), Ok(true));
        assert_eq!(analisador.validar("({[]})"), Ok(true));
        assert_eq!(analisador.validar("([{}])"), Ok(true));
    }

    #[test]
    fn test_balanceamento_incorreto() {
        let mut analisador = AnalisadorSintatico::new();
        assert!(analisador.validar("(]").is_err());
        assert!(analisador.validar("([)]").is_err());
        assert!(analisador.validar("((()").is_err());
        assert!(analisador.validar(")").is_err());
    }

    #[test]
    fn test_balanceamento_complexo() {
        let mut analisador = AnalisadorSintatico::new();
        let codigo = "fn main() { let arr = [1, 2, (3 + 4)]; }";
        assert_eq!(analisador.validar(codigo), Ok(true));
    }
}
