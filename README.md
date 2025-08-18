<div align="center">
  <a href="https://github.com/tyronejosee/prototype_actix_web" target="_blank">
    <img src="icon.svg" alt="logo" width="80">
  </a>
</div>
<div align="center">
  <h1><strong>Prototype Actix Web</strong></h1>
</div>
<br>
<p align="center">
A Backend-only e-commerce system built with Rust and Actix Web, designed with a Modular Monolith architecture for selling custom mechanical keyboards and accessories.
<p>
<p align="center">
  <a href="https://www.rust-lang.org/">
    <img src="https://img.shields.io/badge/rust-2021+-DEA584?logo=rust&logoColor=white" alt="rust-version">
  </a>
  <a href="https://actix.rs/">
    <img src="https://img.shields.io/badge/actix_web-latest-0A7E8C" alt="actix-web">
  </a>
  <a href="https://github.com/launchbadge/sqlx">
    <img src="https://img.shields.io/badge/sqlx-postgresql-336791?logo=postgresql&logoColor=white" alt="sqlx">
  </a>
  <a href="https://serde.rs/">
    <img src="https://img.shields.io/badge/serde-json-orange" alt="serde">
  </a>
  <a href="https://jwt.io/">
    <img src="https://img.shields.io/badge/jwt-authentication-purple" alt="jwt">
  </a>
  <a href="https://github.com/Keats/rust-bcrypt">
    <img src="https://img.shields.io/badge/bcrypt-password%20hashing-yellow" alt="bcrypt">
  </a>
  <a href="https://docs.rs/utoipa/">
    <img src="https://img.shields.io/badge/utoipa-openapi-25A162" alt="utoipa">
  </a>
</p>

## ✅ Prerequisites

- Rust 1.70+
- PostgreSQL 12+

## ⚙️ Installation

Configure Environment.

```bash
cp .env.example .env
# Edit .env with your database credentials
```

Create database.

```bash
createdb prototype_actix_web

# Run migrations (automatically handled on startup)
```

Run the Application.

```bash
cargo run
```

The server will start on `http://localhost:8080`

Visit `http://localhost:8080/swagger-ui/` for interactive API documentation.

## 🗀 Folder Structure

```bash
# Modular Structure
src/
├── main.rs                # Application entry point
├── lib.rs                 # Library exports
├── core/                  # Shared functionality
│   ├── config.rs          # Configuration management
│   ├── database.rs        # Database connection
│   ├── error.rs           # Error handling
│   └── middleware/        # Custom middleware
├── catalog/               # Product catalog module
├── orders/                # Order processing module
├── users/                 # User management module
├── payments/              # Payment processing module
└── shipping/              # Shipping calculations module
```

Each module contains:

- `models.rs` - Data structures and DTOs
- `routes.rs` - HTTP route handlers
- `services.rs` - Business logic
- `db.rs` - Database operations

## 📡 Endpoints

### Authentication

- `POST /api/v1/auth/register` - Register new user
- `POST /api/v1/auth/login` - User login

### Products

- `GET /api/v1/products` - List products (filterable by category)
- `POST /api/v1/products` - Create product
- `GET /api/v1/products/{id}` - Get product details

### Orders

- `POST /api/v1/orders` - Create order
- `GET /api/v1/orders` - Get user orders
- `GET /api/v1/orders/{id}` - Get order details

### Payments

- `POST /api/v1/payments/intents` - Create payment intent
- `GET /api/v1/payments/intents/{id}` - Get payment status
- `POST /api/v1/payments/intents/{id}/confirm` - Confirm payment

### Shipping

- `POST /api/v1/shipping/calculate` - Calculate shipping rates

## ⚖️ License

This project is under the [MIT License](LICENSE).

Enjoy! 🎉
