const models = require('./models');

async function createOrder(orderData) {
  const order = models.createOrder(orderData);
  return order;
}

async function getOrder(orderId) {
  return models.getOrder(orderId);
}

async function getOrderCount() {
  return models.getOrderCount();
}

module.exports = { createOrder, getOrder, getOrderCount };
