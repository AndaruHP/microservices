const express = require('express');
const { formatResponse, formatError, generateId } = require('@microservices/shared');

const app = express();
const PORT = 8095;

app.use(express.json());

const inventory = new Map();

app.post('/inventory', (req, res) => {
  try {
    const { name, sku, quantity, price } = req.body;
    if (!name || !sku || !quantity || !price) {
      return res.status(400).json(formatError('Missing required fields', 400));
    }
    const id = generateId();
    const item = { id, name, sku, quantity, price, updatedAt: new Date().toISOString() };
    inventory.set(id, item);
    console.log(`Inventory item created: ${id}`);
    res.status(201).json(formatResponse(item, 'Inventory item created'));
  } catch (error) {
    console.error('Error creating inventory item:', error.message);
    res.status(500).json(formatError(error.message));
  }
});

app.get('/inventory', (req, res) => {
  const allItems = Array.from(inventory.values());
  res.json(formatResponse(allItems, 'Inventory retrieved'));
});

app.get('/inventory/:id', (req, res) => {
  const item = inventory.get(req.params.id);
  if (!item) {
    return res.status(404).json(formatError('Inventory item not found', 404));
  }
  res.json(formatResponse(item));
});

app.put('/inventory/:id', (req, res) => {
  try {
    const item = inventory.get(req.params.id);
    if (!item) {
      return res.status(404).json(formatError('Inventory item not found', 404));
    }
    const updated = { ...item, ...req.body, updatedAt: new Date().toISOString() };
    inventory.set(req.params.id, updated);
    res.json(formatResponse(updated, 'Inventory item updated'));
  } catch (error) {
    console.error('Error updating inventory:', error.message);
    res.status(500).json(formatError(error.message));
  }
});

app.listen(PORT, () => {
  console.log(`Inventory service running on port ${PORT}`);
});
