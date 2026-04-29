const express = require('express');
const orderService = require('./orderService');

const router = express.Router();

router.post('/', async (req, res) => {
  try {
    const { customerName, product, quantity, price } = req.body;

    if (!customerName || !product || !quantity || !price) {
      return res.status(400).json({ error: 'Missing required fields' });
    }

    const order = await orderService.createOrder(req.body);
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

module.exports = router;
