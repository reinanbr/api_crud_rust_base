use actix_web::{web, HttpRequest, HttpResponse, Result as ActixResult};
use serde_json::json;
use crate::models::{
    RegisterRequest, LoginRequest, TransactionRequest, 
    LoginResponse, BalanceResponse, TransactionResponse, ErrorResponse, User, Transaction
};
use crate::database::Database;
use crate::auth::Auth;
use chrono::Utc;

pub struct AppState {
    pub db: Database,
    pub auth: Auth,
}

pub async fn register(
    data: web::Json<RegisterRequest>,
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse> {
    // Check if user already exists
    match state.db.get_user_by_username(&data.username).await {
        Ok(Some(_)) => {
            return Ok(HttpResponse::Conflict().json(ErrorResponse {
                error: "Username already exists".to_string(),
            }));
        }
        Ok(None) => {}
        Err(e) => {
            log::error!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }));
        }
    }

    // Hash password
    let password_hash = match state.auth.hash_password(&data.password) {
        Ok(hash) => hash,
        Err(e) => {
            log::error!("Password hashing error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }));
        }
    };

    // Create user
    let user = User::new(data.username.clone(), password_hash);

    match state.db.create_user(&user).await {
        Ok(_) => {
            Ok(HttpResponse::Created().json(json!({
                "message": "User created successfully",
                "user_id": user.id
            })))
        }
        Err(e) => {
            log::error!("User creation error: {}", e);
            Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Failed to create user".to_string(),
            }))
        }
    }
}

pub async fn login(
    data: web::Json<LoginRequest>,
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse> {
    // Get user by username
    let user = match state.db.get_user_by_username(&data.username).await {
        Ok(Some(user)) => user,
        Ok(None) => {
            return Ok(HttpResponse::Unauthorized().json(ErrorResponse {
                error: "Invalid credentials".to_string(),
            }));
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }));
        }
    };

    // Verify password
    match state.auth.verify_password(&data.password, &user.password_hash) {
        Ok(true) => {}
        Ok(false) => {
            return Ok(HttpResponse::Unauthorized().json(ErrorResponse {
                error: "Invalid credentials".to_string(),
            }));
        }
        Err(e) => {
            log::error!("Password verification error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }));
        }
    }

    // Generate JWT token
    let token = match state.auth.generate_token(&user.id) {
        Ok(token) => token,
        Err(e) => {
            log::error!("Token generation error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }));
        }
    };

    Ok(HttpResponse::Ok().json(LoginResponse {
        token,
        user_id: user.id,
    }))
}

pub async fn get_balance(
    req: HttpRequest,
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse> {
    let user_id = match extract_user_id_from_token(&req, &state.auth) {
        Ok(user_id) => user_id,
        Err(response) => return Ok(response),
    };

    match state.db.get_user_balance(&user_id).await {
        Ok(balance) => Ok(HttpResponse::Ok().json(BalanceResponse { balance })),
        Err(e) => {
            log::error!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }))
        }
    }
}

pub async fn buy(
    req: HttpRequest,
    data: web::Json<TransactionRequest>,
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse> {
    let user_id = match extract_user_id_from_token(&req, &state.auth) {
        Ok(user_id) => user_id,
        Err(response) => return Ok(response),
    };

    if data.amount <= 0.0 {
        return Ok(HttpResponse::BadRequest().json(ErrorResponse {
            error: "Amount must be positive".to_string(),
        }));
    }

    // Get current balance
    let current_balance = match state.db.get_user_balance(&user_id).await {
        Ok(balance) => balance,
        Err(e) => {
            log::error!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }));
        }
    };

    // Check if user has enough balance
    if current_balance < data.amount {
        return Ok(HttpResponse::BadRequest().json(ErrorResponse {
            error: "Insufficient balance".to_string(),
        }));
    }

    let new_balance = current_balance - data.amount;

    // Create transaction
    let transaction = Transaction::new(user_id.clone(), "buy".to_string(), data.amount);

    // Update balance and create transaction
    match state.db.update_user_balance(&user_id, new_balance).await {
        Ok(_) => {}
        Err(e) => {
            log::error!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }));
        }
    }

    match state.db.create_transaction(&transaction).await {
        Ok(_) => {
            Ok(HttpResponse::Ok().json(TransactionResponse {
                id: transaction.id,
                transaction_type: transaction.transaction_type,
                amount: transaction.amount,
                new_balance,
                timestamp: Utc::now(),
            }))
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            // Try to rollback balance update
            let _ = state.db.update_user_balance(&user_id, current_balance).await;
            Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Transaction failed".to_string(),
            }))
        }
    }
}

pub async fn sell(
    req: HttpRequest,
    data: web::Json<TransactionRequest>,
    state: web::Data<AppState>,
) -> ActixResult<HttpResponse> {
    let user_id = match extract_user_id_from_token(&req, &state.auth) {
        Ok(user_id) => user_id,
        Err(response) => return Ok(response),
    };

    if data.amount <= 0.0 {
        return Ok(HttpResponse::BadRequest().json(ErrorResponse {
            error: "Amount must be positive".to_string(),
        }));
    }

    // Get current balance
    let current_balance = match state.db.get_user_balance(&user_id).await {
        Ok(balance) => balance,
        Err(e) => {
            log::error!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }));
        }
    };

    let new_balance = current_balance + data.amount;

    // Create transaction
    let transaction = Transaction::new(user_id.clone(), "sell".to_string(), data.amount);

    // Update balance and create transaction
    match state.db.update_user_balance(&user_id, new_balance).await {
        Ok(_) => {}
        Err(e) => {
            log::error!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Internal server error".to_string(),
            }));
        }
    }

    match state.db.create_transaction(&transaction).await {
        Ok(_) => {
            Ok(HttpResponse::Ok().json(TransactionResponse {
                id: transaction.id,
                transaction_type: transaction.transaction_type,
                amount: transaction.amount,
                new_balance,
                timestamp: Utc::now(),
            }))
        }
        Err(e) => {
            log::error!("Database error: {}", e);
            // Try to rollback balance update
            let _ = state.db.update_user_balance(&user_id, current_balance).await;
            Ok(HttpResponse::InternalServerError().json(ErrorResponse {
                error: "Transaction failed".to_string(),
            }))
        }
    }
}

fn extract_user_id_from_token(req: &HttpRequest, auth: &Auth) -> Result<String, HttpResponse> {
    let auth_header = match req.headers().get("Authorization") {
        Some(header) => header,
        None => {
            return Err(HttpResponse::Unauthorized().json(ErrorResponse {
                error: "Missing authorization header".to_string(),
            }));
        }
    };

    let auth_str = match auth_header.to_str() {
        Ok(str) => str,
        Err(_) => {
            return Err(HttpResponse::Unauthorized().json(ErrorResponse {
                error: "Invalid authorization header".to_string(),
            }));
        }
    };

    if !auth_str.starts_with("Bearer ") {
        return Err(HttpResponse::Unauthorized().json(ErrorResponse {
            error: "Invalid authorization format".to_string(),
        }));
    }

    let token = &auth_str[7..]; // Remove "Bearer " prefix

    match auth.verify_token(token) {
        Ok(claims) => Ok(claims.sub),
        Err(_) => Err(HttpResponse::Unauthorized().json(ErrorResponse {
            error: "Invalid token".to_string(),
        })),
    }
}
