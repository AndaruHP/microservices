const redis = require('./redisConfig');

const LOCK_PREFIX = 'lock:';
const DEFAULT_TTL = 10000;

class LockService {
  static async acquire(lockKey, clientId, ttl = DEFAULT_TTL) {
    const key = `${LOCK_PREFIX}${lockKey}`;
    const result = await redis.set(key, clientId, 'PX', ttl, 'NX');
    const acquired = result === 'OK';
    console.log(`[LockService] Lock ${acquired ? 'acquired' : 'failed'}: ${lockKey} by ${clientId}`);
    return acquired;
  }

  static async release(lockKey, clientId) {
    const key = `${LOCK_PREFIX}${lockKey}`;
    const current = await redis.get(key);
    if (current === clientId) {
      await redis.del(key);
      console.log(`[LockService] Lock released: ${lockKey} by ${clientId}`);
      return true;
    }
    console.log(`[LockService] Lock release denied: ${lockKey} (wrong client)`);
    return false;
  }

  static async executeWithLock(lockKey, clientId, fn, ttl = DEFAULT_TTL) {
    const acquired = await this.acquire(lockKey, clientId, ttl);
    if (!acquired) {
      throw new Error(`Could not acquire lock: ${lockKey}`);
    }
    try {
      return await fn();
    } finally {
      await this.release(lockKey, clientId);
    }
  }
}

module.exports = { LockService };
