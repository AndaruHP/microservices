const request = require('supertest');
const express = require('express');

const app = express();
app.use(express.json());

const orderHandler = require('../src/orderHandler');
const { metricsMiddleware, metricsEndpoint } = require('../src/metrics');
const { healthHandler } = require('../src/health');

app.use('/orders', orderHandler);
app.get('/health', healthHandler);
app.get('/metrics', metricsEndpoint);

describe('Observability Service', () => {
  describe('POST /orders', () => {
    it('should create a new order', async () => {
      const res = await request(app)
        .post('/orders')
        .send({ customerName: 'John', product: 'Laptop', quantity: 1, price: 999.99 });
      expect(res.status).toBe(201);
      expect(res.body).toHaveProperty('id');
      expect(res.body.customerName).toBe('John');
    });

    it('should return 400 for missing fields', async () => {
      const res = await request(app)
        .post('/orders')
        .send({ customerName: 'John' });
      expect(res.status).toBe(400);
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

  describe('GET /orders/count', () => {
    it('should return order count', async () => {
      const res = await request(app).get('/orders/count');
      expect(res.status).toBe(200);
      expect(res.body).toHaveProperty('count');
      expect(typeof res.body.count).toBe('number');
    });
  });

  describe('GET /health', () => {
    it('should return health status', async () => {
      const res = await request(app).get('/health');
      expect(res.status).toBe(200);
      expect(res.body.status).toBe('healthy');
      expect(res.body).toHaveProperty('uptime');
      expect(res.body).toHaveProperty('memory');
    });
  });

  describe('GET /metrics', () => {
    it('should return prometheus metrics', async () => {
      const res = await request(app).get('/metrics');
      expect(res.status).toBe(200);
      expect(res.text).toContain('http_requests_total');
    });
  });
});
