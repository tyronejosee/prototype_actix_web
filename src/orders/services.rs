use crate::{
    catalog::services::CatalogService,
    core::error::AppError,
    orders::{
        db,
        models::{CreateOrderRequest, Order, OrderResponse, OrderStatus},
    },
};
use sqlx::PgPool;
use uuid::Uuid;

pub struct OrderService;

impl OrderService {
    pub async fn create_order(
        pool: &PgPool,
        user_id: Uuid,
        request: CreateOrderRequest,
    ) -> Result<OrderResponse, AppError> {
        // Validate order items and calculate total
        let mut total_amount = 0i64;

        for item in &request.items {
            if item.quantity <= 0 {
                return Err(AppError::ValidationError(
                    "Item quantity must be positive".to_string(),
                ));
            }

            // Check product exists and has sufficient stock
            let product = CatalogService::get_product_by_id(pool, item.product_id)
                .await?
                .ok_or_else(|| {
                    AppError::NotFound(format!("Product {} not found", item.product_id))
                })?;

            if product.stock_quantity < item.quantity {
                return Err(AppError::ValidationError(format!(
                    "Insufficient stock for product {}",
                    product.name
                )));
            }

            total_amount += product.price * item.quantity as i64;
        }

        // Create order with transaction
        let mut tx = pool
            .begin()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        // Create the order
        let order = db::create_order(&mut tx, user_id, &request, total_amount).await?;

        // Create order items and update stock
        for item in &request.items {
            let product = CatalogService::get_product_by_id(pool, item.product_id)
                .await?
                .unwrap();

            db::create_order_item(
                &mut tx,
                order.id,
                item.product_id,
                item.quantity,
                product.price,
            )
            .await?;

            // Update product stock
            CatalogService::update_stock(pool, item.product_id, -item.quantity).await?;
        }

        tx.commit()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        // Return full order response
        Self::get_order_by_id(pool, order.id).await
    }

    pub async fn get_order_by_id(pool: &PgPool, order_id: Uuid) -> Result<OrderResponse, AppError> {
        let order_data = db::get_order_with_items(pool, order_id).await?;

        if order_data.is_empty() {
            return Err(AppError::NotFound(format!("Order {} not found", order_id)));
        }

        // Convert to response format
        let order = &order_data[0].0;
        let shipping_address: crate::orders::models::ShippingAddress =
            serde_json::from_value(order.shipping_address.clone()).map_err(|_| {
                AppError::InternalError("Invalid shipping address format".to_string())
            })?;

        let items = order_data
            .into_iter()
            .map(
                |(_, item, product_name)| crate::orders::models::OrderItemResponse {
                    id: item.id,
                    product_id: item.product_id,
                    product_name,
                    quantity: item.quantity,
                    unit_price: item.unit_price,
                    total_price: item.total_price,
                },
            )
            .collect();

        Ok(OrderResponse {
            id: order.id,
            user_id: order.user_id,
            status: order.status,
            total_amount: order.total_amount,
            items,
            shipping_address,
            created_at: order.created_at,
        })
    }

    pub async fn get_user_orders(pool: &PgPool, user_id: Uuid) -> Result<Vec<Order>, AppError> {
        db::get_user_orders(pool, user_id).await
    }

    pub async fn update_order_status(
        pool: &PgPool,
        order_id: Uuid,
        new_status: OrderStatus,
    ) -> Result<(), AppError> {
        db::update_order_status(pool, order_id, new_status).await
    }
}
