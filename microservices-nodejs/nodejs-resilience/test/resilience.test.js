const request = require('supertest');
const app = require('../src/index');

describe('Resilience API', () => {
  it('POST /resilience/circuit-breaker - triggers circuit breaker', async () => {
    const res = await request(app).post('/resilience/circuit-breaker');
    expect(res.status).toBe(200);
    expect(res.body.result).toBeDefined();
    expect(res.body.stats).toBeDefined();
  });

  it('POST /resilience/bulkhead - executes with bulkhead', async () => {
    const res = await request(app)
      .post('/resilience/bulkhead')
      .send({ delay: 100 });
    expect(res.status).toBe(200);
    expect(res.body.result.processed).toBe(true);
  });

  it('POST /resilience/rate-limiter - executes with rate limiter', async () => {
    const res = await request(app).post('/resilience/rate-limiter');
    expect(res.status).toBe(200);
    expect(res.body.result.processed).toBe(true);
  });

  it('POST /resilience/time-limiter - executes with time limiter', async () => {
    const res = await request(app)
      .post('/resilience/time-limiter')
      .send({ delay: 100, timeout: 5000 });
    expect(res.status).toBe(200);
    expect(res.body.processed).toBe(true);
  });

  it('POST /resilience/external-service/fail - sets fail mode', async () => {
    const res = await request(app).post('/resilience/external-service/fail');
    expect(res.status).toBe(200);
    expect(res.body.failMode).toBe(true);
  });

  it('POST /resilience/external-service/recover - recovers service', async () => {
    const res = await request(app).post('/resilience/external-service/recover');
    expect(res.status).toBe(200);
    expect(res.body.failMode).toBe(false);
  });

  it('GET /resilience/external-service/count - gets call count', async () => {
    const res = await request(app).get('/resilience/external-service/count');
    expect(res.status).toBe(200);
    expect(res.body.callCount).toBeDefined();
  });

  it('POST /resilience/retry - tests retry pattern', async () => {
    const res = await request(app)
      .post('/resilience/retry')
      .send({ maxRetries: 3, delayMs: 100 });
    expect(res.status).toBe(200);
    expect(res.body.success).toBe(true);
  });
});
