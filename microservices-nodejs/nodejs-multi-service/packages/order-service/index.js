const express = require('express');
const { formatResponse, formatError, generateId } = require('@microservices/shared');

const app = express();
const PORT = 8094;

app.use(express.json());

const orders = new Map();

app.post('/orders', (req, res) => {
  try {
    const { customerName, product, quantity, price } = req.body;
    if (!customerName || !product || !quantity || !price) {
      return res.status(400).json(formatError('Missing required fields', 400));
    }
    const id = generateId();
    const order = { id, customerName, product, quantity, price, status: 'created', createdAt: new Date().toISOString() };
    orders.set(id, order);
    console.log(`Order created: ${id}`);
    res.status(201).json(formatResponse(order, 'Order created'));
  } catch (error) {
    console.error('Error creating order:', error.message);
    res.status(500).json(formatError(error.message));
  }
});

app.get('/orders', (req, res) => {
  const allOrders = Array.from(orders.values());
  res.json(formatResponse(allOrders, 'Orders retrieved'));
});

app.get('/orders/:id', (req, res) => {
  const order = orders.get(req.params.id);
  if (!order) {
    return res.status(404).json(formatError('Order not found', 404));
  }
  res.json(formatResponse(order));
});

app.listen(PORT, () => {
  console.log(`Order service running on port ${PORT}`);
});
