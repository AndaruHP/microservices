const express = require('express');
const orderService = require('./orderService');
const { setOrderCount } = require('./metrics');

const router = express.Router();

router.post('/', async (req, res) => {
  try {
    const { customerName, product, quantity, price } = req.body;

    if (!customerName || !product || !quantity || !price) {
      return res.status(400).json({ error: 'Missing required fields: customerName, product, quantity, price' });
    }

    const order = await orderService.createOrder(req.body);
    setOrderCount(orderService.getOrderCount());
    console.log(`Order created: ${order.id}`);
    res.status(201).json(order);
  } catch (error) {
    console.error('Error creating order:', error.message);
    res.status(500).json({ error: 'Internal server error' });
  }
});

router.get('/:orderId', async (req, res) => {
  try {
    const order = await orderService.getOrder(req.params.orderId);
    if (!order) {
      return res.status(404).json({ error: 'Order not found' });
    }
    res.json(order);
  } catch (error) {
    console.error('Error fetching order:', error.message);
    res.status(500).json({ error: 'Internal server error' });
  }
});

router.get('/count', async (req, res) => {
  try {
    const count = await orderService.getOrderCount();
    res.json({ count });
  } catch (error) {
    console.error('Error getting order count:', error.message);
    res.status(500).json({ error: 'Internal server error' });
  }
});

module.exports = router;
