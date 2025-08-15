use crate::{
    catalog::models::{CreateProductRequest, Product, ProductCategory},
    core::error::AppError,
};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_product(
    pool: &PgPool,
    request: CreateProductRequest,
) -> Result<Product, AppError> {
    let product = sqlx::query_as!(
        Product,
        r#"
        INSERT INTO products (name, description, category, price, stock_quantity, sku, specifications)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, name, description, category as "category: ProductCategory", price, stock_quantity, sku, specifications, created_at, updated_at
        "#,
        request.name,
        request.description,
        request.category as ProductCategory,
        request.price,
        request.stock_quantity,
        request.sku,
        request.specifications
    )
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(product)
}

pub async fn get_products(
    pool: &PgPool,
    category: Option<ProductCategory>,
) -> Result<Vec<Product>, AppError> {
    let products = match category {
        Some(cat) => {
            sqlx::query_as!(
                Product,
                r#"
                SELECT id, name, description, category as "category: ProductCategory", price, stock_quantity, sku, specifications, created_at, updated_at
                FROM products
                WHERE category = $1
                ORDER BY created_at DESC
                "#,
                cat as ProductCategory
            )
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as!(
                Product,
                r#"
                SELECT id, name, description, category as "category: ProductCategory", price, stock_quantity, sku, specifications, created_at, updated_at
                FROM products
                ORDER BY created_at DESC
                "#
            )
            .fetch_all(pool)
            .await
        }
    }
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(products)
}

pub async fn get_product_by_id(pool: &PgPool, id: Uuid) -> Result<Option<Product>, AppError> {
    let product = sqlx::query_as!(
        Product,
        r#"
        SELECT id, name, description, category as "category: ProductCategory", price, stock_quantity, sku, specifications, created_at, updated_at
        FROM products
        WHERE id = $1
        "#,
        id
    )
    .fetch_optional(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(product)
}

pub async fn update_product_stock(
    pool: &PgPool,
    product_id: Uuid,
    new_quantity: i32,
) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE products SET stock_quantity = $1, updated_at = NOW() WHERE id = $2",
        new_quantity,
        product_id
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}
