const redis = require('./redisConfig');

const CACHE_PREFIX = 'cache:';

class CacheService {
  static async get(key) {
    const data = await redis.get(`${CACHE_PREFIX}${key}`);
    if (data) {
      console.log(`[CacheService] Cache hit: ${key}`);
      return JSON.parse(data);
    }
    console.log(`[CacheService] Cache miss: ${key}`);
    return null;
  }

  static async set(key, value, ttlSeconds = 60) {
    await redis.set(`${CACHE_PREFIX}${key}`, JSON.stringify(value), 'EX', ttlSeconds);
    console.log(`[CacheService] Cache set: ${key} (TTL: ${ttlSeconds}s)`);
  }

  static async del(key) {
    await redis.del(`${CACHE_PREFIX}${key}`);
    console.log(`[CacheService] Cache deleted: ${key}`);
  }

  static async clear() {
    const keys = await redis.keys(`${CACHE_PREFIX}*`);
    if (keys.length > 0) {
      await redis.del(keys);
    }
    console.log(`[CacheService] Cache cleared: ${keys.length} keys removed`);
  }
}

module.exports = { CacheService };
