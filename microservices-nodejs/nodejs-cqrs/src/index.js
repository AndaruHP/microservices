const express = require('express');
const { v4: uuidv4 } = require('uuid');
const { CommandHandler } = require('./commandHandler');
const { QueryHandler } = require('./queryHandler');

const app = express();
app.use(express.json());

const PORT = 8087;

app.post('/products', async (req, res) => {
  try {
    const { name, price, quantity } = req.body;
    const id = uuidv4();
    const product = await CommandHandler.createProduct(id, name, price, quantity);
    res.status(201).json(product);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.put('/products/:id', async (req, res) => {
  try {
    const { id } = req.params;
    const { name, price, quantity } = req.body;
    const product = await CommandHandler.updateProduct(id, name, price, quantity);
    res.json(product);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.delete('/products/:id', async (req, res) => {
  try {
    const { id } = req.params;
    const result = await CommandHandler.deleteProduct(id);
    res.json(result);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.get('/products/:id', async (req, res) => {
  try {
    const { id } = req.params;
    const product = await QueryHandler.getProduct(id);
    if (!product) {
      return res.status(404).json({ error: 'Product not found' });
    }
    res.json(product);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.get('/products', async (req, res) => {
  try {
    const products = await QueryHandler.getAllProducts();
    res.json(products);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.get('/products/:id/history', async (req, res) => {
  try {
    const { id } = req.params;
    const history = await QueryHandler.getProductHistory(id);
    res.json(history);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.listen(PORT, () => {
  console.log(`CQRS server running on port ${PORT}`);
});

module.exports = app;
