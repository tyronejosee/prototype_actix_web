use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer};
use dotenv::dotenv;
use env_logger;
use sqlx::PgPool;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod catalog;
mod core;
mod orders;
mod payments;
mod shipping;
mod users;

use core::{config::Config, database::create_pool, error::AppError};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Config,
}

#[actix_web::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();
    env_logger::init();

    let config = Config::from_env()?;
    let pool = create_pool(&config.database_url).await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;

    let app_state = AppState {
        db: pool,
        config: config.clone(),
    };

    #[derive(OpenApi)]
    #[openapi(
        paths(
            catalog::routes::get_products,
            catalog::routes::create_product,
            users::routes::register,
            users::routes::login,
            orders::routes::create_order,
            payments::routes::create_payment_intent,
            shipping::routes::calculate_shipping,
        ),
        components(
            schemas(
                catalog::models::Product,
                catalog::models::CreateProductRequest,
                users::models::User,
                users::models::RegisterRequest,
                users::models::LoginRequest,
                orders::models::Order,
                orders::models::CreateOrderRequest,
                payments::models::PaymentIntent,
                payments::models::CreatePaymentRequest,
                shipping::models::ShippingRate,
                shipping::models::ShippingCalculateRequest,
            )
        ),
        tags(
            (name = "catalog", description = "Product catalog management"),
            (name = "users", description = "User management and authentication"),
            (name = "orders", description = "Order processing"),
            (name = "payments", description = "Payment processing"),
            (name = "shipping", description = "Shipping calculations"),
        )
    )]
    struct ApiDoc;

    println!(
        "🚀 Starting Keeb Commerce API server on {}:{}",
        config.server_host, config.server_port
    );

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header();

        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .wrap(cors)
            .wrap(Logger::default())
            .wrap(core::middleware::auth::AuthMiddleware)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi()),
            )
            .service(
                web::scope("/api/v1")
                    .configure(catalog::routes::config)
                    .configure(users::routes::config)
                    .configure(orders::routes::config)
                    .configure(payments::routes::config)
                    .configure(shipping::routes::config),
            )
    })
    .bind(format!("{}:{}", config.server_host, config.server_port))?
    .run()
    .await?;

    Ok(())
}
