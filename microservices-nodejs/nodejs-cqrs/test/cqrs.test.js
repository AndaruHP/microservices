const request = require('supertest');
const app = require('../src/index');
const { EventStore } = require('../src/eventStore');

afterEach(async () => {
  const events = await EventStore.getAllEvents();
  events.length = 0;
});

describe('CQRS API', () => {
  it('POST /products - creates a product', async () => {
    const res = await request(app)
      .post('/products')
      .send({ name: 'Laptop', price: 999.99, quantity: 50 });
    expect(res.status).toBe(201);
    expect(res.body.name).toBe('Laptop');
    expect(res.body.price).toBe(999.99);
    expect(res.body.id).toBeDefined();
  });

  it('GET /products - lists all products', async () => {
    await request(app)
      .post('/products')
      .send({ name: 'Phone', price: 499.99, quantity: 100 });
    const res = await request(app).get('/products');
    expect(res.status).toBe(200);
    expect(res.body.length).toBe(1);
  });

  it('GET /products/:id - gets a product by id', async () => {
    const createRes = await request(app)
      .post('/products')
      .send({ name: 'Tablet', price: 299.99, quantity: 25 });
    const res = await request(app).get(`/products/${createRes.body.id}`);
    expect(res.status).toBe(200);
    expect(res.body.name).toBe('Tablet');
  });

  it('PUT /products/:id - updates a product', async () => {
    const createRes = await request(app)
      .post('/products')
      .send({ name: 'Monitor', price: 399.99, quantity: 15 });
    const res = await request(app)
      .put(`/products/${createRes.body.id}`)
      .send({ name: 'Gaming Monitor', price: 599.99, quantity: 10 });
    expect(res.status).toBe(200);
    expect(res.body.name).toBe('Gaming Monitor');
  });

  it('DELETE /products/:id - deletes a product', async () => {
    const createRes = await request(app)
      .post('/products')
      .send({ name: 'Keyboard', price: 79.99, quantity: 200 });
    const res = await request(app).delete(`/products/${createRes.body.id}`);
    expect(res.status).toBe(200);
    expect(res.body.deleted).toBe(true);
  });

  it('GET /products/:id/history - gets event history', async () => {
    const createRes = await request(app)
      .post('/products')
      .send({ name: 'Mouse', price: 49.99, quantity: 300 });
    const res = await request(app).get(`/products/${createRes.body.id}/history`);
    expect(res.status).toBe(200);
    expect(res.body.length).toBe(1);
    expect(res.body[0].type).toBe('ProductCreated');
  });
});
