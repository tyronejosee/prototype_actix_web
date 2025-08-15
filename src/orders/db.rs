use crate::{
    core::error::AppError,
    orders::models::{CreateOrderRequest, Order, OrderItem, OrderStatus},
};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub async fn create_order(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    request: &CreateOrderRequest,
    total_amount: i64,
) -> Result<Order, AppError> {
    let shipping_address_json = serde_json::to_value(&request.shipping_address)
        .map_err(|_| AppError::InternalError("Failed to serialize shipping address".to_string()))?;

    let order = sqlx::query_as!(
        Order,
        r#"
        INSERT INTO orders (user_id, status, total_amount, shipping_address)
        VALUES ($1, $2, $3, $4)
        RETURNING id, user_id, status as "status: OrderStatus", total_amount, shipping_address, created_at, updated_at
        "#,
        user_id,
        OrderStatus::Pending as OrderStatus,
        total_amount,
        shipping_address_json
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(order)
}

pub async fn create_order_item(
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
    product_id: Uuid,
    quantity: i32,
    unit_price: i64,
) -> Result<OrderItem, AppError> {
    let total_price = unit_price * quantity as i64;

    let order_item = sqlx::query_as!(
        OrderItem,
        r#"
        INSERT INTO order_items (order_id, product_id, quantity, unit_price, total_price)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, order_id, product_id, quantity, unit_price, total_price
        "#,
        order_id,
        product_id,
        quantity,
        unit_price,
        total_price
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(order_item)
}

pub async fn get_order_with_items(
    pool: &PgPool,
    order_id: Uuid,
) -> Result<Vec<(Order, OrderItem, String)>, AppError> {
    let results = sqlx::query!(
        r#"
        SELECT 
            o.id as order_id, o.user_id, o.status as "order_status: OrderStatus", o.total_amount, o.shipping_address, o.created_at, o.updated_at,
            oi.id as item_id, oi.product_id, oi.quantity, oi.unit_price, oi.total_price,
            p.name as product_name
        FROM orders o
        JOIN order_items oi ON o.id = oi.order_id
        JOIN products p ON oi.product_id = p.id
        WHERE o.id = $1
        "#,
        order_id
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    let mut order_data = Vec::new();

    for row in results {
        let order = Order {
            id: row.order_id,
            user_id: row.user_id,
            status: row.order_status,
            total_amount: row.total_amount,
            shipping_address: row.shipping_address,
            created_at: row.created_at,
            updated_at: row.updated_at,
        };

        let order_item = OrderItem {
            id: row.item_id,
            order_id: row.order_id,
            product_id: row.product_id,
            quantity: row.quantity,
            unit_price: row.unit_price,
            total_price: row.total_price,
        };

        order_data.push((order, order_item, row.product_name));
    }

    Ok(order_data)
}

pub async fn get_user_orders(pool: &PgPool, user_id: Uuid) -> Result<Vec<Order>, AppError> {
    let orders = sqlx::query_as!(
        Order,
        r#"
        SELECT id, user_id, status as "status: OrderStatus", total_amount, shipping_address, created_at, updated_at
        FROM orders
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#,
        user_id
    )
    .fetch_all(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(orders)
}

pub async fn update_order_status(
    pool: &PgPool,
    order_id: Uuid,
    new_status: OrderStatus,
) -> Result<(), AppError> {
    sqlx::query!(
        "UPDATE orders SET status = $1, updated_at = NOW() WHERE id = $2",
        new_status as OrderStatus,
        order_id
    )
    .execute(pool)
    .await
    .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    Ok(())
}
