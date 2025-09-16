# API CRUD em Rust com Teste de Carga

Uma API RESTful completa implementada em Rust com Actix Web, SQLite e autenticação JWT, incluindo um script de teste de carga para simular 10.000 requisições simultâneas.

## 🏗️ Arquitetura

### Tecnologias Utilizadas

- **Framework Web**: Actix Web 4.4
- **Banco de Dados**: SQLite com SQLx
- **Autenticação**: JWT (jsonwebtoken) + bcrypt para hash de senhas
- **Async Runtime**: Tokio
- **Serialização**: Serde
- **Cliente HTTP**: Reqwest (para testes de carga)

### Estrutura do Projeto

```
api_crud_rust_base/
├── src/
│   ├── main.rs           # Servidor principal da API
│   ├── models.rs         # Modelos de dados e estruturas
│   ├── database.rs       # Camada de acesso ao banco de dados
│   ├── auth.rs           # Módulo de autenticação e JWT
│   ├── handlers.rs       # Controladores/handlers dos endpoints
│   └── load_test.rs      # Script de teste de carga
├── migrations/
│   └── 001_initial.sql   # Script de migração do banco
├── Cargo.toml            # Dependências e configurações
├── .env                  # Variáveis de ambiente
└── README.md             # Esta documentação
```

## 📊 Modelos de Dados

### User
- `id`: UUID (chave primária)
- `username`: String único
- `password_hash`: String (senha hasheada com bcrypt)
- `balance`: Float (saldo em decimal)
- `created_at`: DateTime (timestamp de criação)

### Transaction
- `id`: UUID (chave primária)
- `user_id`: UUID (referência ao usuário)
- `type`: Enum ('buy' ou 'sell')
- `amount`: Float (valor da transação)
- `timestamp`: DateTime (timestamp da transação)

## 🛣️ Endpoints da API

### Autenticação

#### POST /api/register
Cria um novo usuário no sistema.

**Request Body:**
```json
{
  "username": "user123",
  "password": "senha123"
}
```

**Response (201 Created):**
```json
{
  "message": "User created successfully",
  "user_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

#### POST /api/login
Autentica um usuário e retorna um token JWT.

**Request Body:**
```json
{
  "username": "user123",
  "password": "senha123"
}
```

**Response (200 OK):**
```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "user_id": "550e8400-e29b-41d4-a716-446655440000"
}
```

### Endpoints Protegidos (Requerem JWT)

#### GET /api/balance
Retorna o saldo atual do usuário autenticado.

**Headers:**
```
Authorization: Bearer <jwt_token>
```

**Response (200 OK):**
```json
{
  "balance": 1500.50
}
```

#### POST /api/buy
Registra uma compra, debitando do saldo do usuário.

**Headers:**
```
Authorization: Bearer <jwt_token>
```

**Request Body:**
```json
{
  "amount": 100.50
}
```

**Response (200 OK):**
```json
{
  "id": "transaction_uuid",
  "transaction_type": "buy",
  "amount": 100.50,
  "new_balance": 1400.00,
  "timestamp": "2025-09-16T10:30:00Z"
}
```

#### POST /api/sell
Registra uma venda, creditando no saldo do usuário.

**Headers:**
```
Authorization: Bearer <jwt_token>
```

**Request Body:**
```json
{
  "amount": 50.25
}
```

**Response (200 OK):**
```json
{
  "id": "transaction_uuid",
  "transaction_type": "sell",
  "amount": 50.25,
  "new_balance": 1450.25,
  "timestamp": "2025-09-16T10:35:00Z"
}
```

## 🚀 Instruções de Instalação e Execução

### Pré-requisitos

1. **Rust** (versão 1.70 ou superior)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   ```

2. **SQLite** (geralmente já instalado na maioria dos sistemas Linux)
   ```bash
   sudo apt-get install sqlite3  # Ubuntu/Debian
   ```

### Configuração do Projeto

1. **Clone ou navegue até o diretório do projeto**
   ```bash
   cd /home/jezuis/Desktop/std/apis/rust/api_crud_rust_base
   ```

2. **Configure as variáveis de ambiente** (o arquivo `.env` já está criado)
   ```bash
   # Verifique se o arquivo .env contém:
   cat .env
   ```

3. **Compile o projeto**
   ```bash
   cargo build --release
   ```

### Executando a Aplicação

1. **Inicie o servidor da API**
   ```bash
   cargo run --bin api_server
   ```
   
   O servidor será iniciado em `http://127.0.0.1:8080`

2. **Em outro terminal, execute o teste de carga**
   ```bash
   cargo run --bin load_test
   ```

### Verificação Manual da API

Você pode testar a API manualmente usando curl:

```bash
# 1. Registrar um usuário
curl -X POST http://127.0.0.1:8080/api/register \
  -H "Content-Type: application/json" \
  -d '{"username": "testuser", "password": "testpass"}'

# 2. Fazer login
curl -X POST http://127.0.0.1:8080/api/login \
  -H "Content-Type: application/json" \
  -d '{"username": "testuser", "password": "testpass"}'

# 3. Verificar saldo (use o token retornado no login)
curl -X GET http://127.0.0.1:8080/api/balance \
  -H "Authorization: Bearer SEU_TOKEN_AQUI"

# 4. Fazer uma venda (para ter saldo)
curl -X POST http://127.0.0.1:8080/api/sell \
  -H "Authorization: Bearer SEU_TOKEN_AQUI" \
  -H "Content-Type: application/json" \
  -d '{"amount": 1000.0}'

# 5. Fazer uma compra
curl -X POST http://127.0.0.1:8080/api/buy \
  -H "Authorization: Bearer SEU_TOKEN_AQUI" \
  -H "Content-Type: application/json" \
  -d '{"amount": 100.0}'
```

## 🧪 Teste de Carga

### Configuração do Teste

O script de teste de carga (`src/load_test.rs`) está configurado para:

- **10.000 requisições** POST para `/api/register`
- **Concorrência máxima**: 500 requisições simultâneas
- **Usuários únicos**: user1, user2, ..., user10000
- **Timeout**: 30 segundos por requisição
- **Métricas coletadas**:
  - Tempo total de execução
  - Taxa de sucesso/falha
  - Requisições por segundo
  - Tempo médio por requisição

### Interpretando os Resultados

O teste fornece uma análise automática:

- **✅ Excelente**: Taxa de sucesso ≥ 99%
- **✅ Boa**: Taxa de sucesso ≥ 95%
- **⚠️ Moderada**: Taxa de sucesso ≥ 90%
- **❌ Baixa**: Taxa de sucesso < 90%

**Throughput:**
- **🚀 Excelente**: >1000 req/s
- **📈 Bom**: >500 req/s
- **📊 Moderado**: >100 req/s
- **⚠️ Baixo**: <100 req/s

## 🔧 Troubleshooting

### Problemas Comuns

1. **Erro "Address already in use"**
   ```bash
   # Encontre e mate o processo na porta 8080
   lsof -ti:8080 | xargs kill -9
   ```

2. **Erro de permissão no banco de dados**
   ```bash
   # Verifique as permissões do diretório
   chmod 755 .
   ```

3. **Dependências não encontradas**
   ```bash
   # Limpe e recompile
   cargo clean
   cargo build --release
   ```

### Logs e Debugging

Os logs são configurados via variável de ambiente `RUST_LOG`:

```bash
# Logs detalhados
RUST_LOG=debug cargo run --bin api_server

# Apenas erros
RUST_LOG=error cargo run --bin api_server
```

## 📈 Otimizações e Melhorias

### Possíveis Melhorias

1. **Pool de Conexões**: Já implementado com SQLx
2. **Cache**: Implementar Redis para sessões
3. **Rate Limiting**: Limitar requisições por IP
4. **Monitoramento**: Adicionar métricas Prometheus
5. **Containerização**: Dockerfile para deploy
6. **CI/CD**: GitHub Actions para testes automatizados

### Configurações de Performance

Para ambientes de produção, considere:

```toml
# Cargo.toml - profile otimizado
[profile.release]
lto = true
codegen-units = 1
panic = "abort"
```

## 📝 Licença

Este projeto é de uso educacional e demonstrativo.

---

**Desenvolvido com ❤️ em Rust** 🦀
