const { GenericContainer, Wait } = require('testcontainers');
const request = require('supertest');
const express = require('express');

let container;
let app;

beforeAll(async () => {
  container = await new GenericContainer('postgres:16-alpine')
    .withEnvironment({
      POSTGRES_USER: 'testuser',
      POSTGRES_PASSWORD: 'testpass',
      POSTGRES_DB: 'testdb'
    })
    .withExposedPorts(5432)
    .withWaitStrategy(Wait.forLogMessage('database system is ready to accept connections'))
    .start();

  const connectionString = `postgresql://testuser:testpass@${container.getHost()}:${container.getMappedPort(5432)}/testdb`;

  const repository = require('../src/repository');
  await repository.initPool(connectionString);
  await repository.createTable();

  app = express();
  app.use(express.json());

  const productHandler = require('../src/productHandler');
  app.use('/products', productHandler);
}, 60000);

afterAll(async () => {
  const repository = require('../src/repository');
  await repository.close();
  if (container) {
    await container.stop();
  }
});

describe('Product Service with Testcontainers', () => {
  describe('POST /products', () => {
    it('should create a product in the database', async () => {
      const res = await request(app)
        .post('/products')
        .send({ name: 'Test Product', price: 29.99, category: 'electronics' });
      expect(res.status).toBe(201);
      expect(res.body).toHaveProperty('id');
      expect(res.body.name).toBe('Test Product');
      expect(res.body.price).toBe(29.99);
    });

    it('should return 400 for missing fields', async () => {
      const res = await request(app)
        .post('/products')
        .send({ name: 'Test' });
      expect(res.status).toBe(400);
    });
  });

  describe('GET /products/:productId', () => {
    it('should get a product from the database', async () => {
      const createRes = await request(app)
        .post('/products')
        .send({ name: 'Fetch Product', price: 49.99 });
      const res = await request(app).get(`/products/${createRes.body.id}`);
      expect(res.status).toBe(200);
      expect(res.body.name).toBe('Fetch Product');
    });

    it('should return 404 for non-existent product', async () => {
      const res = await request(app).get('/products/nonexistent');
      expect(res.status).toBe(404);
    });
  });

  describe('PUT /products/:productId', () => {
    it('should update a product in the database', async () => {
      const createRes = await request(app)
        .post('/products')
        .send({ name: 'Update Me', price: 10.99 });
      const res = await request(app)
        .put(`/products/${createRes.body.id}`)
        .send({ name: 'Updated Product', price: 99.99 });
      expect(res.status).toBe(200);
      expect(res.body.name).toBe('Updated Product');
      expect(res.body.price).toBe(99.99);
    });

    it('should return 404 for non-existent product', async () => {
      const res = await request(app)
        .put('/products/nonexistent')
        .send({ name: 'Update' });
      expect(res.status).toBe(404);
    });
  });

  describe('DELETE /products/:productId', () => {
    it('should delete a product from the database', async () => {
      const createRes = await request(app)
        .post('/products')
        .send({ name: 'Delete Me', price: 5.99 });
      const deleteRes = await request(app).delete(`/products/${createRes.body.id}`);
      expect(deleteRes.status).toBe(204);

      const getRes = await request(app).get(`/products/${createRes.body.id}`);
      expect(getRes.status).toBe(404);
    });

    it('should return 404 for non-existent product', async () => {
      const res = await request(app).delete('/products/nonexistent');
      expect(res.status).toBe(404);
    });
  });
});
