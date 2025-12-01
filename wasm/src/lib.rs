use proxy_wasm::traits::{Context, HttpContext as HttpContextTrait, RootContext as RootContextTrait};
use proxy_wasm::types::*;
use serde::{Serialize, Deserialize};
use serde_json;
use rsa::{RsaPrivateKey, PaddingScheme};
use rsa::pkcs1::FromRsaPrivateKey;
use rsa::pkcs8::FromPrivateKey;
use sha2::{Sha256, Digest};

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    iss: String,
    exp: usize,
}

// Header padrão JWT
#[derive(Serialize)]
struct JwtHeader {
    alg: String,
    typ: String,
}

// Função para codificar em Base64URL (sem padding)
fn base64url_encode(data: &[u8]) -> String {
    use base64::{Engine as _, engine::general_purpose};
    let encoded = general_purpose::STANDARD.encode(data);
    encoded
        .trim_end_matches('=')
        .replace('+', "-")
        .replace('/', "_")
}

// Função para criar e assinar JWT manualmente
fn create_jwt(claims: &Claims, private_key_pem: &str) -> Result<String, String> {
    // 1. Criar header
    let header = JwtHeader {
        alg: "RS256".to_string(),
        typ: "JWT".to_string(),
    };
    
    // 2. Serializar header e payload
    let header_json = serde_json::to_string(&header)
        .map_err(|e| format!("Erro ao serializar header: {}", e))?;
    let payload_json = serde_json::to_string(&claims)
        .map_err(|e| format!("Erro ao serializar payload: {}", e))?;
    
    // 3. Codificar em Base64URL
    let header_b64 = base64url_encode(header_json.as_bytes());
    let payload_b64 = base64url_encode(payload_json.as_bytes());
    
    // 4. Criar mensagem para assinar (header.payload)
    let message = format!("{}.{}", header_b64, payload_b64);
    
    // 5. Carregar chave privada RSA
    // Tenta primeiro PKCS#1, depois PKCS#8
    let private_key = if private_key_pem.contains("BEGIN RSA PRIVATE KEY") {
        RsaPrivateKey::from_pkcs1_pem(private_key_pem)
            .map_err(|e| format!("Erro ao carregar chave PKCS#1: {}", e))?
    } else {
        // PKCS#8 (BEGIN PRIVATE KEY)
        RsaPrivateKey::from_pkcs8_pem(private_key_pem)
            .map_err(|e| format!("Erro ao carregar chave PKCS#8: {}", e))?
    };
    
    // 6. Hash SHA256 da mensagem
    let mut hasher = Sha256::new();
    hasher.update(message.as_bytes());
    let hash = hasher.finalize();
    
    // 7. Assinar com RSA usando PKCS1v15 padding
    let padding = PaddingScheme::new_pkcs1v15_sign(Some(rsa::Hash::SHA2_256));
    let signature = private_key.sign(padding, &hash)
        .map_err(|e| format!("Erro ao assinar: {}", e))?;
    
    // 8. Codificar assinatura em Base64URL
    let signature_b64 = base64url_encode(&signature);
    
    // 9. Montar JWT final (header.payload.signature)
    Ok(format!("{}.{}.{}", header_b64, payload_b64, signature_b64))
}

proxy_wasm::main! {{
    proxy_wasm::set_log_level(LogLevel::Debug);
    proxy_wasm::set_root_context(|_| -> Box<dyn RootContextTrait> { Box::new(RootContext { private_key: None }) });
    proxy_wasm::set_http_context(|_, _| -> Box<dyn HttpContextTrait> { Box::new(HttpContext {}) });
}}

struct RootContext {
    private_key: Option<String>,
}

impl Context for RootContext {}

impl RootContextTrait for RootContext {
    fn on_vm_start(&mut self, _: usize) -> bool {
        true
    }

    fn on_configure(&mut self, config_size: usize) -> bool {
        // Lê a configuração que contém a chave privada
        if config_size > 0 {
            if let Some(config_bytes) = self.get_plugin_configuration() {
                if let Ok(config_str) = String::from_utf8(config_bytes) {
                    // Tenta fazer parse do JSON
                    if let Ok(config) = serde_json::from_str::<serde_json::Value>(&config_str) {
                        if let Some(key) = config.get("private_key").and_then(|v| v.as_str()) {
                            // Armazena a chave usando set_shared_data para acesso do HttpContext
                            if let Err(e) = self.set_shared_data("private_key", Some(key.as_bytes()), Some(0)) {
                                let _ = proxy_wasm::hostcalls::log(LogLevel::Error, &format!("Erro ao armazenar chave: {:?}", e));
                                return false;
                            }
                            self.private_key = Some(key.to_string());
                            let _ = proxy_wasm::hostcalls::log(LogLevel::Info, "Chave privada carregada e armazenada");
                            return true;
                        }
                    }
                    // Se não for JSON válido, assume que é a chave diretamente (se não estiver vazio)
                    let trimmed = config_str.trim();
                    if !trimmed.is_empty() && trimmed.starts_with("-----BEGIN") {
                        if let Err(e) = self.set_shared_data("private_key", Some(trimmed.as_bytes()), Some(0)) {
                            let _ = proxy_wasm::hostcalls::log(LogLevel::Error, &format!("Erro ao armazenar chave: {:?}", e));
                            return false;
                        }
                        self.private_key = Some(trimmed.to_string());
                        let _ = proxy_wasm::hostcalls::log(LogLevel::Info, "Chave privada carregada (texto direto)");
                        return true;
                    }
                }
            }
        }
        let _ = proxy_wasm::hostcalls::log(LogLevel::Warn, "Nenhuma chave privada encontrada na configuração");
        true
    }
}

struct HttpContext;

impl Context for HttpContext {}

impl HttpContextTrait for HttpContext {
    fn on_http_request_headers(&mut self, _: usize, _: bool) -> Action {
        let maybe_header = self.get_http_request_header("x-client-application");

        if let Some(client) = maybe_header {
            // Obtém a chave privada do root context via get_shared_data
            // O root context deve ter armazenado a chave usando set_shared_data
            let (data_opt, _) = self.get_shared_data("private_key");
            let private_key = match data_opt {
                Some(data) => {
                    match String::from_utf8(data) {
                        Ok(key) if !key.is_empty() => key,
                        _ => {
                            let _ = proxy_wasm::hostcalls::log(LogLevel::Error, "Chave privada inválida");
                            return Action::Continue;
                        }
                    }
                }
                _ => {
                    let _ = proxy_wasm::hostcalls::log(LogLevel::Error, "Chave privada não encontrada. Configure via Envoy config.");
                    return Action::Continue;
                }
            };

            // Obtém timestamp atual
            let current_time = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as usize;
            
            let claims = Claims {
                sub: client.clone(),
                iss: "envoy-wasm".into(),
                exp: current_time + 300, // 5 minutos
            };

            match create_jwt(&claims, &private_key) {
                Ok(jwt) => {
                    // Adiciona o JWT no header da requisição para ser encaminhado ao backend
                    self.set_http_request_header("x-generated-jwt", Some(&jwt));
                    let _ = proxy_wasm::hostcalls::log(LogLevel::Info, &format!("JWT gerado para: {} - será encaminhado ao backend", client));
                }
                Err(e) => {
                    let _ = proxy_wasm::hostcalls::log(LogLevel::Error, &format!("Erro ao gerar JWT: {}", e));
                }
            }
        }

        Action::Continue
    }
}
