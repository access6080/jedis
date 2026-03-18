use std::collections::HashMap;
use crate::error::JepisError;
use anyhow::Result;

pub struct Store {
    pub db: HashMap<String, String>,

}


impl Store {
    pub fn new() -> Self {
        Self {
            db: HashMap::new(),
        }
    }
    
    pub fn load(s: HashMap<String, String>) -> Result<Self> {
        let mut store = Self::new();
        
        for (k, v) in s {
            store.db.insert(k, v);
        }
        
        Ok(store)
    }

    pub fn get(&self, key: &str) -> Result<String, JepisError> {
       self.db.get(key)
           .map(|v| v.to_string())
           .ok_or_else(|| JepisError::InvalidOperation(key.to_string()))
    }

    pub fn set(&mut self, key: String, value: String) -> String {
      match self.db.insert(key, value.clone()) {
          Some(old_value) =>
              format!("Updated: replace old value {} with value {}", old_value, value),
          None => "Inserted: New value inserted".to_string()
      }

    }

    pub fn remove(&mut self, key: String) -> String {
        match self.db.remove(&key) {
            Some(val) => format!("Key: {} with value: {} deleted successfully", key, val),
            None => "Key not found".to_string()
        }
    }

    pub fn list(&self) -> Vec<(String, String)> {
        let mut result = Vec::new();

        for (k, v) in self.db.iter() {
            result.push((k.to_string(), v.to_string()));
        }

        result
    }


}