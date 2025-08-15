use crate::{
    catalog::{
        db,
        models::{CreateProductRequest, Product, ProductCategory},
    },
    core::error::AppError,
};
use sqlx::PgPool;
use uuid::Uuid;

pub struct CatalogService;

impl CatalogService {
    pub async fn create_product(
        pool: &PgPool,
        request: CreateProductRequest,
    ) -> Result<Product, AppError> {
        // Validate business rules
        if request.price <= 0 {
            return Err(AppError::ValidationError(
                "Price must be greater than 0".to_string(),
            ));
        }

        if request.stock_quantity < 0 {
            return Err(AppError::ValidationError(
                "Stock quantity cannot be negative".to_string(),
            ));
        }

        db::create_product(pool, request).await
    }

    pub async fn get_products(
        pool: &PgPool,
        category: Option<ProductCategory>,
    ) -> Result<Vec<Product>, AppError> {
        db::get_products(pool, category).await
    }

    pub async fn get_product_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Product>, AppError> {
        db::get_product_by_id(pool, id).await
    }

    pub async fn update_stock(
        pool: &PgPool,
        product_id: Uuid,
        quantity_change: i32,
    ) -> Result<(), AppError> {
        let product = db::get_product_by_id(pool, product_id).await?;

        if let Some(product) = product {
            let new_quantity = product.stock_quantity + quantity_change;
            if new_quantity < 0 {
                return Err(AppError::ValidationError("Insufficient stock".to_string()));
            }
            db::update_product_stock(pool, product_id, new_quantity).await?;
        } else {
            return Err(AppError::NotFound(format!(
                "Product with id {} not found",
                product_id
            )));
        }

        Ok(())
    }
}
