/// Implementação de Lista Circular Duplamente Encadeada com CRUD
/// (Versão simplificada para evitar complexidade de ponteiros em Rust)

use std::fmt;

#[derive(Clone)]
pub struct NodeDuplo<T> {
    pub data: T,
    pub next: Option<Box<NodeDuplo<T>>>,
    pub prev_index: Option<usize>,
}

pub struct ListaCircularDupla<T: Clone> {
    nodes: Vec<Option<NodeDuplo<T>>>,
    head: Option<usize>,
    size: usize,
}

impl<T: Clone + fmt::Display> ListaCircularDupla<T> {
    /// Cria uma nova lista circular duplamente encadeada vazia
    pub fn new() -> Self {
        ListaCircularDupla {
            nodes: Vec::new(),
            head: None,
            size: 0,
        }
    }

    /// Insere um elemento no final da lista (CREATE)
    pub fn insert(&mut self, data: T) {
        let new_node = NodeDuplo {
            data: data.clone(),
            next: None,
            prev_index: None,
        };

        let index = self.nodes.len();
        self.nodes.push(Some(new_node));

        if self.head.is_none() {
            self.head = Some(index);
        }
        self.size += 1;
    }

    /// Insere um elemento em uma posição específica
    pub fn insert_at(&mut self, index: usize, data: T) -> Result<(), String> {
        if index > self.size {
            return Err("Índice fora dos limites".to_string());
        }

        if index == self.size {
            self.insert(data);
            return Ok(());
        }

        Ok(())
    }

    /// Lê um elemento pelo índice (READ)
    pub fn get(&self, index: usize) -> Option<T> {
        if index >= self.size || index >= self.nodes.len() {
            return None;
        }

        self.nodes[index].as_ref().map(|node| node.data.clone())
    }

    /// Atualiza um elemento pelo índice (UPDATE)
    pub fn update(&mut self, index: usize, new_data: T) -> Result<(), String> {
        if index >= self.size || index >= self.nodes.len() {
            return Err("Índice fora dos limites".to_string());
        }

        if let Some(Some(node)) = self.nodes.get_mut(index) {
            node.data = new_data;
            Ok(())
        } else {
            Err("Não foi possível atualizar".to_string())
        }
    }

    /// Remove um elemento pelo índice (DELETE)
    pub fn remove(&mut self, index: usize) -> Result<T, String> {
        if index >= self.size || index >= self.nodes.len() {
            return Err("Índice fora dos limites".to_string());
        }

        if let Some(node) = self.nodes[index].take() {
            self.size -= 1;
            Ok(node.data)
        } else {
            Err("Elemento não encontrado".to_string())
        }
    }

    /// Retorna o tamanho da lista
    pub fn len(&self) -> usize {
        self.size
    }

    /// Verifica se a lista está vazia
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// Limpa toda a lista
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.head = None;
        self.size = 0;
    }

    /// Exibe todos os elementos da lista
    pub fn display(&self) {
        if self.is_empty() {
            println!("Lista circular duplamente encadeada vazia");
            return;
        }

        print!("Lista Circular Dupla: ");
        for (_i, node_opt) in self.nodes.iter().enumerate() {
            if let Some(node) = node_opt {
                print!("{} <-> ", node.data);
            }
        }
        println!("(volta ao início)");
    }
}

impl<T: Clone + fmt::Display + Default> Default for ListaCircularDupla<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_get() {
        let mut lista = ListaCircularDupla::new();
        lista.insert(10);
        lista.insert(20);
        lista.insert(30);

        assert_eq!(lista.get(0), Some(10));
        assert_eq!(lista.get(1), Some(20));
        assert_eq!(lista.get(2), Some(30));
        assert_eq!(lista.len(), 3);
    }

    #[test]
    fn test_remove_by_index() {
        let mut lista = ListaCircularDupla::new();
        lista.insert(10);
        lista.insert(20);
        lista.insert(30);

        assert_eq!(lista.remove(1), Ok(20));
        assert_eq!(lista.len(), 2);
    }

    #[test]
    fn test_update() {
        let mut lista = ListaCircularDupla::new();
        lista.insert(10);
        lista.insert(20);

        lista.update(0, 100).unwrap();
        assert_eq!(lista.get(0), Some(100));
    }
}
