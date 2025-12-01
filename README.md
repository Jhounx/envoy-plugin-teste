# Envoy WASM JWT Plugin

Sistema completo com plugin WASM em Rust que gera JWT baseado no header `x-client-application`.

## 📁 Estrutura do Projeto

```
envoy-wasm-jwt/
├── envoy.yaml
├── docker-compose.yaml
├── wasm/
│   ├── Cargo.toml
│   └── src/lib.rs
└── keys/
    ├── private.pem
    └── public.pem
```

## 🚀 Como Usar

### 1. Compilar o Plugin WASM

Execute o script de build na raiz do projeto:

```bash
./build.sh
```

O script irá:
- Instalar Rust 1.71.0 (se necessário)
- Instalar o target `wasm32-wasi` (se necessário)
- Compilar o plugin WASM
- Copiar o arquivo `envoy-wasm-jwt.wasm` para a raiz do projeto

O arquivo compilado estará em:
```
./envoy-wasm-jwt.wasm
```

### 2. Subir o Envoy com Docker Compose

```bash
docker-compose up
```

Para ver os logs:

```bash
docker logs -f envoy-wasm-jwt-envoy-1
```

### 3. Testar

#### Opção 1: Usar o script de teste (recomendado)

```bash
./test.sh
```

O script executa vários testes automaticamente e mostra os resultados.

#### Opção 2: Testar manualmente

**Sem header → sem JWT:**
```bash
curl -i http://localhost:9090/
```
Resultado: resposta sem o header `x-generated-jwt`.

**Com header → JWT gerado:**
```bash
curl -i -H "x-client-application: klore-app" http://localhost:9090/
```
Resultado: resposta com o header `x-generated-jwt` contendo o JWT gerado.

**Ver apenas o JWT:**
```bash
curl -s -i -H "x-client-application: klore-app" http://localhost:9090/ | grep -i "x-generated-jwt"
```

**Testar com diferentes aplicações:**
```bash
curl -i -H "x-client-application: minha-app" http://localhost:9090/
curl -i -H "x-client-application: api-service" http://localhost:9090/
```

### 4. Validar o JWT

Você pode validar o JWT em [https://jwt.io/](https://jwt.io/) usando o conteúdo do arquivo `keys/public.pem`.

## 🔧 Como Funciona

1. O plugin WASM intercepta requisições HTTP no Envoy
2. Verifica se existe o header `x-client-application`
3. Se existir, lê a chave privada RSA de `/keys/private.pem`
4. Gera um JWT com:
   - `sub`: valor do header `x-client-application`
   - `iss`: "envoy-wasm"
   - `exp`: timestamp atual + 300 segundos (5 minutos)
5. Adiciona o JWT no header `x-generated-jwt` da requisição

## 📝 Notas

- As chaves RSA já foram geradas no diretório `keys/`
- O plugin implementa a assinatura JWT manualmente usando `rsa` e `sha2` (compatíveis com WASM)
- O JWT é válido por 5 minutos (300 segundos)
- Para produção com AWS KMS, seria necessário usar extensões out-of-process do Envoy

## 🔧 Implementação

O JWT é implementado manualmente seguindo o padrão RFC 7519:
1. **Header**: `{"alg":"RS256","typ":"JWT"}` codificado em Base64URL
2. **Payload**: Claims (sub, iss, exp) codificado em Base64URL
3. **Assinatura**: RSA-SHA256 do `header.payload` codificado em Base64URL
4. **Token final**: `header.payload.signature`

A implementação usa:
- `rsa` v0.5 para operações RSA
- `sha2` para hash SHA-256
- `serde_json` para serialização JSON
- `base64` para codificação Base64URL

