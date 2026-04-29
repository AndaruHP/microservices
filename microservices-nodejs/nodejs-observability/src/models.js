const orders = new Map();
let orderIdCounter = 0;

function createOrder(orderData) {
  orderIdCounter++;
  const order = {
    id: String(orderIdCounter),
    customerName: orderData.customerName,
    product: orderData.product,
    quantity: orderData.quantity,
    price: orderData.price,
    status: 'created',
    createdAt: new Date().toISOString()
  };
  orders.set(order.id, order);
  return order;
}

function getOrder(orderId) {
  return orders.get(orderId) || null;
}

function getOrderCount() {
  return orders.size;
}

module.exports = { createOrder, getOrder, getOrderCount };
