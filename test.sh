#!/bin/bash

# Script para testar a implementação do JWT WASM

set -e

echo "🧪 Testando implementação JWT WASM"
echo "===================================="
echo ""

# Cores para output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Verifica se o Envoy está rodando
echo "1️⃣ Verificando se o Envoy está rodando..."
if ! curl -s http://localhost:9090/ > /dev/null 2>&1; then
    echo -e "${RED}❌ Envoy não está respondendo na porta 9090${NC}"
    echo "   Execute: docker-compose up"
    exit 1
fi
echo -e "${GREEN}✅ Envoy está rodando${NC}"
echo ""

# Teste 1: Sem header (não deve gerar JWT)
echo "2️⃣ Teste 1: Requisição SEM header x-client-application"
echo "   (Não deve gerar JWT)"
echo "   Comando: curl -i http://localhost:9090/"
echo ""
RESPONSE1=$(curl -s -i http://localhost:9090/)
if echo "$RESPONSE1" | grep -q "x-generated-jwt"; then
    echo -e "${YELLOW}⚠️  JWT foi gerado (não esperado)${NC}"
else
    echo -e "${GREEN}✅ Nenhum JWT gerado (esperado)${NC}"
fi
echo "$RESPONSE1" | head -10
echo ""

# Teste 2: Com header (deve gerar JWT)
echo "3️⃣ Teste 2: Requisição COM header x-client-application"
echo "   (Deve gerar JWT)"
echo "   Comando: curl -i -H 'x-client-application: klore-app' http://localhost:9090/"
echo ""
RESPONSE2=$(curl -s -i -H "x-client-application: klore-app" http://localhost:9090/)
if echo "$RESPONSE2" | grep -q "x-generated-jwt"; then
    JWT=$(echo "$RESPONSE2" | grep -i "x-generated-jwt" | cut -d' ' -f2 | tr -d '\r')
    echo -e "${GREEN}✅ JWT gerado com sucesso!${NC}"
    echo "   JWT: ${JWT:0:50}..."
    echo ""
    echo "   Para validar o JWT completo, use:"
    echo "   curl -s -i -H 'x-client-application: klore-app' http://localhost:8080/ | grep -i 'x-generated-jwt'"
else
    echo -e "${RED}❌ JWT não foi gerado${NC}"
fi
echo "$RESPONSE2" | head -15
echo ""

# Teste 3: Diferentes valores
echo "4️⃣ Teste 3: Testando com diferentes valores"
for app in "test-app" "my-service" "api-client"; do
    echo "   Testando com: $app"
    RESPONSE=$(curl -s -i -H "x-client-application: $app" http://localhost:9090/)
    if echo "$RESPONSE" | grep -q "x-generated-jwt"; then
        echo -e "   ${GREEN}✅ JWT gerado para $app${NC}"
    else
        echo -e "   ${RED}❌ Falha ao gerar JWT para $app${NC}"
    fi
done
echo ""

# Teste 4: Validar estrutura do JWT
echo "5️⃣ Teste 4: Validando estrutura do JWT"
JWT_FULL=$(curl -s -i -H "x-client-application: klore-app" http://localhost:9090/ | grep -i "x-generated-jwt" | cut -d' ' -f2 | tr -d '\r')
if [ -n "$JWT_FULL" ]; then
    PARTS=$(echo "$JWT_FULL" | tr '.' '\n' | wc -l | tr -d ' ')
    if [ "$PARTS" -eq 3 ]; then
        echo -e "${GREEN}✅ JWT tem estrutura correta (3 partes separadas por ponto)${NC}"
        echo "   Partes:"
        echo "$JWT_FULL" | cut -d'.' -f1 | head -c 20 && echo "... (header)"
        echo "$JWT_FULL" | cut -d'.' -f2 | head -c 20 && echo "... (payload)"
        echo "$JWT_FULL" | cut -d'.' -f3 | head -c 20 && echo "... (signature)"
    else
        echo -e "${RED}❌ JWT não tem estrutura correta (esperado 3 partes, encontrado $PARTS)${NC}"
    fi
else
    echo -e "${RED}❌ Não foi possível obter JWT${NC}"
fi
echo ""

# Teste 5: Verificar logs do Envoy
echo "6️⃣ Teste 5: Verificando logs do Envoy"
echo "   Últimas linhas dos logs:"
docker logs envoy_jwt_teste-envoy-1 2>&1 | grep -i "jwt\|wasm\|error" | tail -5 || echo "   Nenhum log relevante encontrado"
echo ""

echo "===================================="
echo "✅ Testes concluídos!"
echo ""
echo "📝 Para validar o JWT completo:"
echo "   1. Acesse https://jwt.io/"
echo "   2. Cole o JWT gerado"
echo "   3. Use a chave pública de keys/public.pem para validar"
echo ""
echo "📋 Para ver o JWT completo:"
echo "   curl -s -i -H 'x-client-application: klore-app' http://localhost:8080/ | grep -i 'x-generated-jwt'"

