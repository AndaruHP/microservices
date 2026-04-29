const orders = new Map();

async function saveOrder(order) {
  orders.set(order.orderId, order);
  return order;
}

async function getOrder(orderId) {
  return orders.get(orderId) || null;
}

async function updateOrder(orderId, updates) {
  const order = orders.get(orderId);
  if (!order) {
    throw new Error(`Order ${orderId} not found`);
  }
  const updated = { ...order, ...updates, updatedAt: new Date().toISOString() };
  orders.set(orderId, updated);
  return updated;
}

async function getAllOrders() {
  return Array.from(orders.values());
}

module.exports = { saveOrder, getOrder, updateOrder, getAllOrders };
