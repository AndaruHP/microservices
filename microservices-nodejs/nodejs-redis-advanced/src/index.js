const express = require('express');
const redis = require('./redisConfig');
const { LockService } = require('./lockService');
const { RateLimiter } = require('./rateLimiter');
const { CacheService } = require('./cacheService');
const { PubSub } = require('./pubsub');

const app = express();
app.use(express.json());

const PORT = 8088;

app.get('/data/:key', async (req, res) => {
  try {
    const { key } = req.params;
    const cached = await CacheService.get(key);
    if (cached) {
      return res.json({ ...cached, source: 'cache' });
    }
    const value = await redis.get(`data:${key}`);
    if (!value) {
      return res.status(404).json({ error: 'Key not found' });
    }
    const data = { key, value: JSON.parse(value) };
    await CacheService.set(key, data, 30);
    res.json({ ...data, source: 'redis' });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.post('/data/:key', async (req, res) => {
  try {
    const { key } = req.params;
    const { value, ttl } = req.body;
    await redis.set(`data:${key}`, JSON.stringify(value), 'EX', ttl || 60);
    await CacheService.del(key);
    console.log(`[API] Data stored: ${key}`);
    res.status(201).json({ key, value, stored: true });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.delete('/data/:key', async (req, res) => {
  try {
    const { key } = req.params;
    await redis.del(`data:${key}`);
    await CacheService.del(key);
    console.log(`[API] Data deleted: ${key}`);
    res.json({ key, deleted: true });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.post('/data/notify', async (req, res) => {
  try {
    const { message } = req.body;
    const receivers = await PubSub.publish(message);
    res.json({ sent: true, receivers });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.get('/rate-limit/:clientId', async (req, res) => {
  try {
    const { clientId } = req.params;
    const { maxRequests = 10, windowMs = 60000 } = req.query;
    const result = await RateLimiter.check(
      clientId,
      parseInt(maxRequests),
      parseInt(windowMs)
    );
    res.json(result);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.post('/locks/acquire/:lockKey', async (req, res) => {
  try {
    const { lockKey } = req.params;
    const { clientId, ttl } = req.body;
    const acquired = await LockService.acquire(lockKey, clientId, ttl);
    res.json({ lockKey, clientId, acquired });
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.post('/locks/execute/:lockKey', async (req, res) => {
  try {
    const { lockKey } = req.params;
    const { clientId, ttl, operation } = req.body;
    const result = await LockService.executeWithLock(
      lockKey,
      clientId,
      async () => {
        console.log(`[LockService] Executing operation: ${operation}`);
        return { executed: operation, lockKey, clientId };
      },
      ttl
    );
    res.json(result);
  } catch (error) {
    console.error(`Error: ${error.message}`);
    res.status(500).json({ error: error.message });
  }
});

app.listen(PORT, () => {
  console.log(`Redis Advanced server running on port ${PORT}`);
  PubSub.subscribe((data) => {
    console.log(`[Server] Notification received: ${data.message}`);
  });
});

module.exports = app;
