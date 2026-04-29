const request = require('supertest');
const app = require('../src/index');

describe('Reactive API', () => {
  it('POST /users - creates a user', async () => {
    const res = await request(app)
      .post('/users')
      .send({ name: 'John', email: 'john@test.com', age: 30 });
    expect(res.status).toBe(201);
    expect(res.body.name).toBe('John');
    expect(res.body.id).toBeDefined();
  });

  it('GET /users - lists all users', async () => {
    const res = await request(app).get('/users');
    expect(res.status).toBe(200);
    expect(Array.isArray(res.body)).toBe(true);
  });

  it('GET /users/count - gets user count', async () => {
    const res = await request(app).get('/users/count');
    expect(res.status).toBe(200);
    expect(res.body.count).toBeDefined();
  });

  it('POST /users/bulk - bulk creates users', async () => {
    const res = await request(app)
      .post('/users/bulk')
      .send({
        users: [
          { name: 'Alice', email: 'alice@test.com', age: 25 },
          { name: 'Bob', email: 'bob@test.com', age: 28 }
        ]
      });
    expect(res.status).toBe(201);
    expect(res.body.length).toBe(2);
  });

  it('GET /users/search - searches users', async () => {
    const res = await request(app)
      .get('/users/search')
      .query({ q: 'john' });
    expect(res.status).toBe(200);
    expect(Array.isArray(res.body)).toBe(true);
  });

  it('POST /users - validates input', async () => {
    const res = await request(app)
      .post('/users')
      .send({ name: '', email: 'invalid', age: 200 });
    expect(res.status).toBe(400);
    expect(res.body.errors).toBeDefined();
  });
});
