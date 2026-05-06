/// Implementação de Lista Simples com CRUD
/// A operação de exclusão é feita por índice (posição)

use std::fmt;

#[derive(Clone, Debug)]
pub struct Node<T> {
    data: T,
    next: Option<Box<Node<T>>>,
}

pub struct ListaSimples<T> {
    head: Option<Box<Node<T>>>,
    size: usize,
}

impl<T: Clone + fmt::Display> ListaSimples<T> {
    /// Cria uma nova lista simples vazia
    pub fn new() -> Self {
        ListaSimples {
            head: None,
            size: 0,
        }
    }

    /// Insere um elemento no final da lista (CREATE)
    pub fn insert(&mut self, data: T) {
        let new_node = Box::new(Node {
            data,
            next: None,
        });

        if self.head.is_none() {
            self.head = Some(new_node);
        } else {
            let mut current = &mut self.head;
            while let Some(node) = current {
                if node.next.is_none() {
                    node.next = Some(new_node);
                    break;
                }
                current = &mut node.next;
            }
        }
        self.size += 1;
    }

    /// Insere um elemento em uma posição específica
    pub fn insert_at(&mut self, index: usize, data: T) -> Result<(), String> {
        if index > self.size {
            return Err("Índice fora dos limites".to_string());
        }

        let new_node = Box::new(Node {
            data,
            next: None,
        });

        if index == 0 {
            let mut node = new_node;
            node.next = self.head.take();
            self.head = Some(node);
        } else {
            let mut current = &mut self.head;
            for _ in 0..index - 1 {
                if let Some(node) = current {
                    current = &mut node.next;
                } else {
                    return Err("Índice inválido".to_string());
                }
            }

            if let Some(node) = current {
                let mut new_node = new_node;
                new_node.next = node.next.take();
                node.next = Some(new_node);
            }
        }
        self.size += 1;
        Ok(())
    }

    /// Lê um elemento pelo índice (READ)
    pub fn get(&self, index: usize) -> Option<T> {
        if index >= self.size {
            return None;
        }

        let mut current = &self.head;
        for _ in 0..index {
            if let Some(node) = current {
                current = &node.next;
            } else {
                return None;
            }
        }

        current.as_ref().map(|node| node.data.clone())
    }

    /// Atualiza um elemento pelo índice (UPDATE)
    pub fn update(&mut self, index: usize, new_data: T) -> Result<(), String> {
        if index >= self.size {
            return Err("Índice fora dos limites".to_string());
        }

        let mut current = &mut self.head;
        for _ in 0..index {
            if let Some(node) = current {
                current = &mut node.next;
            } else {
                return Err("Índice inválido".to_string());
            }
        }

        if let Some(node) = current {
            node.data = new_data;
            Ok(())
        } else {
            Err("Não foi possível atualizar".to_string())
        }
    }

    /// Remove um elemento pelo índice (DELETE)
    pub fn remove(&mut self, index: usize) -> Result<T, String> {
        if index >= self.size {
            return Err("Índice fora dos limites".to_string());
        }

        if index == 0 {
            if let Some(mut node) = self.head.take() {
                self.head = node.next.take();
                self.size -= 1;
                return Ok(node.data);
            }
        }

        let mut current = &mut self.head;
        for _ in 0..index - 1 {
            if let Some(node) = current {
                current = &mut node.next;
            } else {
                return Err("Índice inválido".to_string());
            }
        }

        if let Some(node) = current {
            if let Some(mut next_node) = node.next.take() {
                let data = next_node.data.clone();
                node.next = next_node.next.take();
                self.size -= 1;
                return Ok(data);
            }
        }

        Err("Erro ao remover elemento".to_string())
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
        self.head = None;
        self.size = 0;
    }

    /// Exibe todos os elementos da lista
    pub fn display(&self) {
        if self.is_empty() {
            println!("Lista vazia");
            return;
        }

        print!("Lista: ");
        let mut current = &self.head;
        while let Some(node) = current {
            print!("{} -> ", node.data);
            current = &node.next;
        }
        println!("None");
    }
}

impl<T> Default for ListaSimples<T>
where
    T: Clone + fmt::Display,
{
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_get() {
        let mut lista = ListaSimples::new();
        lista.insert(10);
        lista.insert(20);
        lista.insert(30);

        assert_eq!(lista.get(0), Some(10));
        assert_eq!(lista.get(1), Some(20));
        assert_eq!(lista.get(2), Some(30));
    }

    #[test]
    fn test_remove_by_index() {
        let mut lista = ListaSimples::new();
        lista.insert(10);
        lista.insert(20);
        lista.insert(30);

        assert_eq!(lista.remove(1), Ok(20));
        assert_eq!(lista.len(), 2);
        assert_eq!(lista.get(1), Some(30));
    }

    #[test]
    fn test_update() {
        let mut lista = ListaSimples::new();
        lista.insert(10);
        lista.insert(20);

        lista.update(0, 100).unwrap();
        assert_eq!(lista.get(0), Some(100));
    }
}
