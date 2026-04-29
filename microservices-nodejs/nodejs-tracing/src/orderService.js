const { trace } = require('@opentelemetry/api');
const models = require('./models');

const tracer = trace.getTracer('order-service');

async function createOrder(orderData) {
  return await tracer.startActiveSpan('createOrder', async (span) => {
    try {
      span.setAttribute('order.customerName', orderData.customerName);
      span.setAttribute('order.product', orderData.product);
      span.setAttribute('order.quantity', orderData.quantity);
      span.setAttribute('order.price', orderData.price);

      const order = models.createOrder(orderData);
      span.setAttribute('order.id', order.id);
      console.log(`Order created: ${order.id}`);
      return order;
    } catch (error) {
      span.recordException(error);
      span.setStatus({ code: 2, message: error.message });
      throw error;
    } finally {
      span.end();
    }
  });
}

async function getOrder(orderId) {
  return await tracer.startActiveSpan('getOrder', async (span) => {
    try {
      span.setAttribute('order.id', orderId);

      const order = models.getOrder(orderId);
      if (!order) {
        span.setStatus({ code: 2, message: 'Order not found' });
        return null;
      }
      return order;
    } catch (error) {
      span.recordException(error);
      span.setStatus({ code: 2, message: error.message });
      throw error;
    } finally {
      span.end();
    }
  });
}

module.exports = { createOrder, getOrder };
