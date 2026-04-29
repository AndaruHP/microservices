const Redis = require('ioredis');

const redis = new Redis({
  host: process.env.REDIS_HOST || 'localhost',
  port: process.env.REDIS_PORT || 6379,
  maxRetriesPerRequest: null,
  retryStrategy: (times) => {
    const delay = Math.min(times * 50, 2000);
    console.log(`[RedisConfig] Reconnecting in ${delay}ms (attempt ${times})`);
    return delay;
  }
});

redis.on('connect', () => {
  console.log('[RedisConfig] Connected to Redis');
});

redis.on('error', (err) => {
  console.error(`[RedisConfig] Redis error: ${err.message}`);
});

redis.on('close', () => {
  console.log('[RedisConfig] Redis connection closed');
});

module.exports = redis;
