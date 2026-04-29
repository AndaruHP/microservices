const request = require('supertest');
const app = require('../src/index');

describe('Redis Advanced API', () => {
  it('POST /data/:key - stores data', async () => {
    const res = await request(app)
      .post('/data/testkey')
      .send({ value: { msg: 'hello' }, ttl: 120 });
    expect(res.status).toBe(201);
    expect(res.body.stored).toBe(true);
  });

  it('POST /data/notify - publishes notification', async () => {
    const res = await request(app)
      .post('/data/notify')
      .send({ message: 'test notification' });
    expect(res.status).toBe(200);
    expect(res.body.sent).toBe(true);
  });

  it('GET /rate-limit/:clientId - checks rate limit', async () => {
    const res = await request(app)
      .get('/rate-limit/test-client')
      .query({ maxRequests: 10, windowMs: 60000 });
    expect(res.status).toBe(200);
    expect(res.body.allowed).toBe(true);
  });

  it('POST /locks/acquire/:lockKey - acquires lock', async () => {
    const res = await request(app)
      .post('/locks/acquire/test-lock')
      .send({ clientId: 'worker-1', ttl: 10000 });
    expect(res.status).toBe(200);
    expect(res.body.acquired).toBe(true);
  });

  it('POST /locks/execute/:lockKey - executes with lock', async () => {
    const res = await request(app)
      .post('/locks/execute/test-lock')
      .send({ clientId: 'worker-1', ttl: 10000, operation: 'test' });
    expect(res.status).toBe(200);
    expect(res.body.executed).toBe('test');
  });

  it('DELETE /data/:key - deletes data', async () => {
    await request(app)
      .post('/data/delkey')
      .send({ value: 'temp', ttl: 60 });
    const res = await request(app).delete('/data/delkey');
    expect(res.status).toBe(200);
    expect(res.body.deleted).toBe(true);
  });
});
