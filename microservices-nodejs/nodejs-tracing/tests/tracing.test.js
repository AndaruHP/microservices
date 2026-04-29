const request = require('supertest');
const express = require('express');

const app = express();
app.use(express.json());

const orderHandler = require('../src/orderHandler');
app.use('/orders', orderHandler);

describe('Tracing Service', () => {
  describe('POST /orders', () => {
    it('should create a new order', async () => {
      const res = await request(app)
        .post('/orders')
        .send({ customerName: 'John', product: 'Laptop', quantity: 1, price: 999.99 });
      expect(res.status).toBe(201);
      expect(res.body).toHaveProperty('id');
      expect(res.body.customerName).toBe('John');
      expect(res.body.product).toBe('Laptop');
    });

    it('should return 400 for missing fields', async () => {
      const res = await request(app)
        .post('/orders')
        .send({ customerName: 'John' });
      expect(res.status).toBe(400);
      expect(res.body.error).toBeDefined();
    });
  });

  describe('GET /orders/:orderId', () => {
    it('should get an order by ID', async () => {
      const createRes = await request(app)
        .post('/orders')
        .send({ customerName: 'Jane', product: 'Phone', quantity: 2, price: 499.99 });
      const res = await request(app).get(`/orders/${createRes.body.id}`);
      expect(res.status).toBe(200);
      expect(res.body.customerName).toBe('Jane');
    });

    it('should return 404 for non-existent order', async () => {
      const res = await request(app).get('/orders/9999');
      expect(res.status).toBe(404);
    });
  });
});
