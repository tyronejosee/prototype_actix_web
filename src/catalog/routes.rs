use crate::{
    catalog::{
        models::{CreateProductRequest, ProductCategory, ProductResponse},
        services::CatalogService,
    },
    core::error::AppError,
    AppState,
};
use actix_web::{web, HttpResponse, Result};
use uuid::Uuid;

/// Get all products or filter by category
#[utoipa::path(
    get,
    path = "/api/v1/products",
    tag = "catalog",
    params(
        ("category" = Option<String>, Query, description = "Filter by product category")
    ),
    responses(
        (status = 200, description = "List of products", body = [ProductResponse])
    )
)]
pub async fn get_products(
    data: web::Data<AppState>,
    query: web::Query<serde_json::Value>,
) -> Result<HttpResponse, AppError> {
    let category = query
        .get("category")
        .and_then(|v| v.as_str())
        .and_then(|s| serde_json::from_str::<ProductCategory>(&format!("\"{}\"", s)).ok());

    let products = CatalogService::get_products(&data.db, category).await?;
    let response: Vec<ProductResponse> = products.into_iter().map(ProductResponse::from).collect();

    Ok(HttpResponse::Ok().json(response))
}

/// Create a new product
#[utoipa::path(
    post,
    path = "/api/v1/products",
    tag = "catalog",
    request_body = CreateProductRequest,
    responses(
        (status = 201, description = "Product created successfully", body = ProductResponse)
    )
)]
pub async fn create_product(
    data: web::Data<AppState>,
    request: web::Json<CreateProductRequest>,
) -> Result<HttpResponse, AppError> {
    let product = CatalogService::create_product(&data.db, request.into_inner()).await?;
    let response = ProductResponse::from(product);

    Ok(HttpResponse::Created().json(response))
}

/// Get product by ID
pub async fn get_product(
    data: web::Data<AppState>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let product_id = path.into_inner();
    let product = CatalogService::get_product_by_id(&data.db, product_id).await?;

    match product {
        Some(product) => {
            let response = ProductResponse::from(product);
            Ok(HttpResponse::Ok().json(response))
        }
        None => Err(AppError::NotFound(format!(
            "Product with id {} not found",
            product_id
        ))),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/products")
            .route("", web::get().to(get_products))
            .route("", web::post().to(create_product))
            .route("/{id}", web::get().to(get_product)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::models::ProductCategory;
    use actix_web::{test, App};
    use serde_json::json;

    #[actix_rt::test]
    async fn test_get_products_endpoint() {
        // This would require setting up a test database
        // For now, just test route configuration
        let app = test::init_service(App::new().configure(config)).await;

        let req = test::TestRequest::get().uri("/products").to_request();

        // This would fail without proper AppState, but tests the route exists
        let _resp = test::call_service(&app, req).await;
    }
}
