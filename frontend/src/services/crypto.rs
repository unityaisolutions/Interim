use js_sys::{Array, Uint8Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Crypto, CryptoKey, SubtleCrypto};

pub struct CryptoService {
    crypto: Crypto,
    subtle: SubtleCrypto,
}

impl CryptoService {
    pub fn new() -> Result<Self, String> {
        let window = web_sys::window().ok_or("No window object")?;
        let crypto = window.crypto().map_err(|_| "No crypto object")?;
        let subtle = crypto.subtle();
        
        Ok(Self { crypto, subtle })
    }
    
    pub async fn generate_key(&self) -> Result<CryptoKey, String> {
        let key_gen_params = js_sys::Object::new();
        js_sys::Reflect::set(&key_gen_params, &"name".into(), &"AES-GCM".into())
            .map_err(|_| "Failed to set algorithm")?;
        js_sys::Reflect::set(&key_gen_params, &"length".into(), &256.into())
            .map_err(|_| "Failed to set key length")?;
        
        let key_usages = Array::new();
        key_usages.push(&"encrypt".into());
        key_usages.push(&"decrypt".into());
        
        let promise = self.subtle.generate_key_with_object(
            &key_gen_params,
            false,
            &key_usages
        ).map_err(|_| "Failed to generate key")?;
        
        let key = JsFuture::from(promise).await
            .map_err(|_| "Key generation failed")?;
        
        Ok(key.into())
    }
    
    pub async fn encrypt(&self, key: &CryptoKey, data: &[u8]) -> Result<Vec<u8>, String> {
        let iv = self.generate_iv();
        
        let algorithm = js_sys::Object::new();
        js_sys::Reflect::set(&algorithm, &"name".into(), &"AES-GCM".into())
            .map_err(|_| "Failed to set algorithm")?;
        js_sys::Reflect::set(&algorithm, &"iv".into(), &iv)
            .map_err(|_| "Failed to set IV")?;
        
        let data_array = Uint8Array::from(data);
        
        let promise = self.subtle.encrypt_with_object_and_u8_array(
            &algorithm,
            key,
            &data_array
        ).map_err(|_| "Failed to encrypt")?;
        
        let encrypted = JsFuture::from(promise).await
            .map_err(|_| "Encryption failed")?;
        
        let encrypted_array = Uint8Array::new(&encrypted);
        let mut result = vec![0u8; encrypted_array.length() as usize];
        encrypted_array.copy_to(&mut result);
        
        Ok(result)
    }
    
    pub async fn decrypt(&self, key: &CryptoKey, iv: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
        let algorithm = js_sys::Object::new();
        js_sys::Reflect::set(&algorithm, &"name".into(), &"AES-GCM".into())
            .map_err(|_| "Failed to set algorithm")?;
        js_sys::Reflect::set(&algorithm, &"iv".into(), &Uint8Array::from(iv))
            .map_err(|_| "Failed to set IV")?;
        
        let data_array = Uint8Array::from(data);
        
        let promise = self.subtle.decrypt_with_object_and_u8_array(
            &algorithm,
            key,
            &data_array
        ).map_err(|_| "Failed to decrypt")?;
        
        let decrypted = JsFuture::from(promise).await
            .map_err(|_| "Decryption failed")?;
        
        let decrypted_array = Uint8Array::new(&decrypted);
        let mut result = vec![0u8; decrypted_array.length() as usize];
        decrypted_array.copy_to(&mut result);
        
        Ok(result)
    }
    
    fn generate_iv(&self) -> Uint8Array {
        let iv = Uint8Array::new_with_length(12);
        self.crypto.get_random_values_with_u8_array(&iv).unwrap();
        iv
    }
}